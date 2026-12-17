//! UI Automation provider of the main Dock window and the focus-mode hotkeys (ADR-022).
//!
//! The UIA core calls providers on its own threads (`ProviderOptions_ServerSideProvider`,
//! no `UseComThreading`), so every COM object here holds only plain values and reads a
//! snapshot behind `STATE`. The UI thread publishes snapshots; actions (Invoke, SetFocus,
//! hotkeys) go back through the handler, which must only post to the UI loop. No lock is
//! held across an OS call or the handler.

// windows-rs keeps the SDK's CamelCase names for the UIA constants matched below.
#![allow(non_upper_case_globals)]

mod contrast;

pub use contrast::{SystemColors, high_contrast_colors};

use std::sync::{Arc, Mutex, MutexGuard};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Com::SAFEARRAY;
use windows::Win32::System::Ole::{SafeArrayCreateVector, SafeArrayPutElement};
use windows::Win32::System::Variant::{VARIANT, VT_I4};
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    HOT_KEY_MODIFIERS, MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, SetForegroundWindow, WM_GETOBJECT, WM_HOTKEY,
};
use windows::core::{Error, HRESULT, IUnknown, IUnknownImpl, Interface, Result, implement};

use super::window_manager::os_error;
use crate::core::a11y::{A11yNode, A11yRole, TreeChange, diff};
use crate::platform::PlatformResult;

/// What the provider or a hotkey asks the UI thread to do. Keys are `A11yNode::key`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum A11yAction {
    Invoke(u32),
    Focus(u32),
    /// `WM_HOTKEY` id registered through [`register_hotkey`].
    Hotkey(i32),
}

type Handler = Arc<dyn Fn(A11yAction) + Send + Sync>;

struct State {
    /// Main Dock window (raw value; 0 = not attached). Mirrors are never exposed.
    hwnd: isize,
    nodes: Vec<A11yNode>,
    focus: Option<u32>,
    handler: Option<Handler>,
}

static STATE: Mutex<State> = Mutex::new(State {
    hwnd: 0,
    nodes: Vec::new(),
    focus: None,
    handler: None,
});

fn state() -> MutexGuard<'static, State> {
    // A panic while holding it cannot leave the plain data half-written in a harmful way.
    STATE.lock().unwrap_or_else(|p| p.into_inner())
}

fn hwnd_of(raw: isize) -> HWND {
    HWND(raw as *mut core::ffi::c_void)
}

/// Exposes `hwnd` (the main Dock) to UI Automation; `handler` receives actions on any thread.
pub fn attach(hwnd: HWND, handler: impl Fn(A11yAction) + Send + Sync + 'static) {
    let mut s = state();
    s.hwnd = hwnd.0 as isize;
    s.handler = Some(Arc::new(handler));
}

/// Disconnects the providers (before the window is destroyed) and drops the snapshot.
pub fn detach() {
    let hwnd = std::mem::replace(&mut state().hwnd, 0);
    if hwnd != 0 {
        // SAFETY: documented way to tell UIA the window's providers are gone; `hwnd` is
        // still alive (called before DestroyWindow).
        unsafe {
            UiaReturnRawElementProvider(hwnd_of(hwnd), WPARAM(0), LPARAM(0), None);
        }
    }
    let mut s = state();
    s.nodes.clear();
    s.focus = None;
    s.handler = None;
}

/// Publishes the current children and keyboard focus, raising the matching events when a
/// client listens.
pub fn publish(nodes: Vec<A11yNode>, focus: Option<u32>) {
    let (hwnd, change, renamed, focus_moved) = {
        let mut s = state();
        if s.hwnd == 0 {
            return;
        }
        let change = diff(&s.nodes, &nodes);
        let renamed: Vec<(u32, String, String)> = if change == TreeChange::Values {
            s.nodes
                .iter()
                .zip(&nodes)
                .filter(|(a, b)| a.name != b.name)
                .map(|(a, b)| (b.key, a.name.clone(), b.name.clone()))
                .collect()
        } else {
            Vec::new()
        };
        let focus_moved = focus.filter(|_| focus != s.focus);
        s.nodes = nodes;
        s.focus = focus;
        (s.hwnd, change, renamed, focus_moved)
    };
    // SAFETY: plain query.
    if !unsafe { UiaClientsAreListening() }.as_bool() {
        return;
    }
    if change == TreeChange::Structure {
        let root: IRawElementProviderSimple = Root { hwnd }.into();
        // HWND-hosted elements carry the runtime id {UiaRuntimeId prefix 42, hwnd}.
        let mut rid = [42, hwnd as i32];
        // SAFETY: `rid` outlives the call; `root` is a live provider.
        if let Err(e) = unsafe {
            UiaRaiseStructureChangedEvent(
                &root,
                StructureChangeType_ChildrenInvalidated,
                rid.as_mut_ptr(),
                rid.len() as i32,
            )
        } {
            tracing::debug!(error = %e, "UIA structure event not raised");
        }
    }
    for (key, old, new) in renamed {
        let item: IRawElementProviderSimple = Item { hwnd, key }.into();
        let (old, new) = (VARIANT::from(old.as_str()), VARIANT::from(new.as_str()));
        // SAFETY: both variants live across the call; `item` is a live provider.
        if let Err(e) =
            unsafe { UiaRaiseAutomationPropertyChangedEvent(&item, UIA_NamePropertyId, &old, &new) }
        {
            tracing::debug!(error = %e, "UIA name event not raised");
        }
    }
    if let Some(key) = focus_moved {
        let item: IRawElementProviderSimple = Item { hwnd, key }.into();
        // SAFETY: `item` is a live provider.
        if let Err(e) = unsafe { UiaRaiseAutomationEvent(&item, UIA_AutomationFocusChangedEventId) }
        {
            tracing::debug!(error = %e, "UIA focus event not raised");
        }
    }
}

/// Called first by the Dock's window procedure: answers `WM_GETOBJECT` for the UIA root and
/// routes `WM_HOTKEY`, both only for the attached (main) window.
pub fn on_message(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
    if msg != WM_GETOBJECT && msg != WM_HOTKEY {
        return None;
    }
    let (attached, handler) = {
        let s = state();
        (s.hwnd, s.handler.clone())
    };
    if attached == 0 || attached != hwnd.0 as isize {
        return None;
    }
    if msg == WM_HOTKEY {
        if let Some(h) = handler {
            h(A11yAction::Hotkey(wp.0 as i32));
        }
        return Some(LRESULT(0));
    }
    // The object id travels in the low 32 bits; other ids (MSAA client etc.) go to DefWindowProc.
    if lp.0 as i32 != UiaRootObjectId {
        return None;
    }
    let root: IRawElementProviderSimple = Root { hwnd: attached }.into();
    // SAFETY: documented reply to WM_GETOBJECT with the exact message arguments.
    Some(unsafe { UiaReturnRawElementProvider(hwnd, wp, lp, &root) })
}

// ---- keyboard focus mode ----

pub const MOD_ALT: u32 = 0x1;
pub const MOD_CONTROL: u32 = 0x2;
pub const MOD_SHIFT: u32 = 0x4;
pub const MOD_WIN: u32 = 0x8;

/// Registers `id` (`MOD_*` flags, virtual key) on the attached window; repeats are dropped.
pub fn register_hotkey(id: i32, modifiers: u32, vk: u32) -> PlatformResult<()> {
    let hwnd = state().hwnd;
    if hwnd == 0 {
        return Err(crate::platform::PlatformError::Os {
            api: "RegisterHotKey",
            code: 0,
        });
    }
    // SAFETY: our own live window; a taken combination just fails.
    unsafe {
        RegisterHotKey(
            Some(hwnd_of(hwnd)),
            id,
            HOT_KEY_MODIFIERS(modifiers) | MOD_NOREPEAT,
            vk,
        )
    }
    .map_err(|e| os_error("RegisterHotKey", &e))
}

pub fn unregister_hotkey(id: i32) {
    let hwnd = state().hwnd;
    if hwnd == 0 {
        return;
    }
    // SAFETY: our own window; an id that is not registered just fails.
    if let Err(e) = unsafe { UnregisterHotKey(Some(hwnd_of(hwnd)), id) } {
        tracing::trace!(error = %e, id, "hotkey was not registered");
    }
}

/// Makes the Dock the foreground window; returns the previous one (raw, 0 = none) and
/// whether the switch was granted. Allowed right after our hotkey (we got the last input).
pub fn take_foreground() -> (isize, bool) {
    let hwnd = state().hwnd;
    // SAFETY: plain query.
    let previous = unsafe { GetForegroundWindow() }.0 as isize;
    if hwnd == 0 {
        return (previous, false);
    }
    // SAFETY: our own window; refusal (focus-steal prevention) is reported, not fatal.
    let taken = unsafe { SetForegroundWindow(hwnd_of(hwnd)) }.as_bool();
    (if previous == hwnd { 0 } else { previous }, taken)
}

/// Whether the main Dock is the foreground window.
pub fn dock_is_foreground() -> bool {
    let hwnd = state().hwnd;
    // SAFETY: plain query.
    hwnd != 0 && unsafe { GetForegroundWindow() }.0 as isize == hwnd
}

// ---- COM objects ----

fn not_available() -> Error {
    Error::from_hresult(HRESULT(UIA_E_ELEMENTNOTAVAILABLE as i32))
}

/// No element: S_OK with a null out pointer.
fn none<T>() -> Result<T> {
    Err(Error::empty())
}

fn node(hwnd: isize, key: u32) -> Result<A11yNode> {
    let s = state();
    if s.hwnd != hwnd {
        return Err(not_available());
    }
    s.nodes
        .iter()
        .find(|n| n.key == key)
        .cloned()
        .ok_or_else(not_available)
}

fn send(action: A11yAction) {
    let handler = state().handler.clone();
    if let Some(h) = handler {
        h(action);
    }
}

fn item(hwnd: isize, key: u32) -> IRawElementProviderFragment {
    Item { hwnd, key }.into()
}

fn runtime_id(parts: [i32; 2]) -> Result<*mut SAFEARRAY> {
    // SAFETY: a 2-element VT_I4 vector; each put copies one i32 from a live local. On a put
    // failure the array is leaked (never happens for in-range indices).
    unsafe {
        let sa = SafeArrayCreateVector(VT_I4, 0, 2);
        if sa.is_null() {
            return Err(Error::from_hresult(HRESULT(0x8007_000E_u32 as i32))); // E_OUTOFMEMORY
        }
        for (i, v) in parts.iter().enumerate() {
            let idx = i as i32;
            SafeArrayPutElement(sa, &idx, (v as *const i32).cast())?;
        }
        Ok(sa)
    }
}

#[implement(
    IRawElementProviderSimple,
    IRawElementProviderFragment,
    IRawElementProviderFragmentRoot
)]
struct Root {
    hwnd: isize,
}

impl IRawElementProviderSimple_Impl for Root_Impl {
    fn ProviderOptions(&self) -> Result<ProviderOptions> {
        Ok(ProviderOptions_ServerSideProvider)
    }
    fn GetPatternProvider(&self, _id: UIA_PATTERN_ID) -> Result<IUnknown> {
        none()
    }
    fn GetPropertyValue(&self, id: UIA_PROPERTY_ID) -> Result<VARIANT> {
        Ok(match id {
            UIA_ControlTypePropertyId => VARIANT::from(UIA_ToolBarControlTypeId.0),
            UIA_NamePropertyId => VARIANT::from("WinMcDock"),
            UIA_AutomationIdPropertyId => VARIANT::from("WinMcDock.Dock"),
            _ => VARIANT::default(),
        })
    }
    fn HostRawElementProvider(&self) -> Result<IRawElementProviderSimple> {
        // SAFETY: our window; a destroyed one only makes the call fail.
        unsafe { UiaHostProviderFromHwnd(hwnd_of(self.hwnd)) }
    }
}

impl IRawElementProviderFragment_Impl for Root_Impl {
    fn Navigate(&self, direction: NavigateDirection) -> Result<IRawElementProviderFragment> {
        let s = state();
        let pick = match direction {
            NavigateDirection_FirstChild => s.nodes.first(),
            NavigateDirection_LastChild => s.nodes.last(),
            _ => None,
        };
        match pick {
            Some(n) if s.hwnd == self.hwnd => Ok(item(self.hwnd, n.key)),
            _ => none(),
        }
    }
    fn GetRuntimeId(&self) -> Result<*mut SAFEARRAY> {
        // The host provider supplies the root's id.
        Ok(std::ptr::null_mut())
    }
    fn BoundingRectangle(&self) -> Result<UiaRect> {
        Ok(UiaRect::default())
    }
    fn GetEmbeddedFragmentRoots(&self) -> Result<*mut SAFEARRAY> {
        Ok(std::ptr::null_mut())
    }
    fn SetFocus(&self) -> Result<()> {
        Ok(())
    }
    fn FragmentRoot(&self) -> Result<IRawElementProviderFragmentRoot> {
        Ok(self.to_interface())
    }
}

impl IRawElementProviderFragmentRoot_Impl for Root_Impl {
    fn ElementProviderFromPoint(&self, x: f64, y: f64) -> Result<IRawElementProviderFragment> {
        let s = state();
        let hit = s
            .nodes
            .iter()
            .find(|n| n.rect.contains(x.floor() as i32, y.floor() as i32));
        match hit {
            Some(n) if s.hwnd == self.hwnd => Ok(item(self.hwnd, n.key)),
            _ => none(),
        }
    }
    fn GetFocus(&self) -> Result<IRawElementProviderFragment> {
        let s = state();
        match s.focus.filter(|k| s.nodes.iter().any(|n| n.key == *k)) {
            Some(k) if s.hwnd == self.hwnd => Ok(item(self.hwnd, k)),
            _ => none(),
        }
    }
}

#[implement(
    IRawElementProviderSimple,
    IRawElementProviderFragment,
    IInvokeProvider
)]
struct Item {
    hwnd: isize,
    key: u32,
}

impl IRawElementProviderSimple_Impl for Item_Impl {
    fn ProviderOptions(&self) -> Result<ProviderOptions> {
        Ok(ProviderOptions_ServerSideProvider)
    }
    fn GetPatternProvider(&self, id: UIA_PATTERN_ID) -> Result<IUnknown> {
        let n = node(self.hwnd, self.key)?;
        if id == UIA_InvokePatternId && n.role == A11yRole::Button {
            Ok(self.to_interface::<IInvokeProvider>().cast()?)
        } else {
            none()
        }
    }
    fn GetPropertyValue(&self, id: UIA_PROPERTY_ID) -> Result<VARIANT> {
        let n = node(self.hwnd, self.key)?;
        let focused = state().focus == Some(self.key);
        Ok(match id {
            UIA_ControlTypePropertyId => VARIANT::from(match n.role {
                A11yRole::Button => UIA_ButtonControlTypeId.0,
                A11yRole::ListItem => UIA_ListItemControlTypeId.0,
            }),
            UIA_NamePropertyId => VARIANT::from(n.name.as_str()),
            UIA_AutomationIdPropertyId => VARIANT::from(format!("item-{}", n.key).as_str()),
            UIA_ItemStatusPropertyId if !n.status.is_empty() => VARIANT::from(n.status.as_str()),
            UIA_IsKeyboardFocusablePropertyId => VARIANT::from(true),
            UIA_HasKeyboardFocusPropertyId => VARIANT::from(focused),
            UIA_IsEnabledPropertyId => VARIANT::from(true),
            UIA_IsInvokePatternAvailablePropertyId => VARIANT::from(n.role == A11yRole::Button),
            _ => VARIANT::default(),
        })
    }
    fn HostRawElementProvider(&self) -> Result<IRawElementProviderSimple> {
        none()
    }
}

impl IRawElementProviderFragment_Impl for Item_Impl {
    fn Navigate(&self, direction: NavigateDirection) -> Result<IRawElementProviderFragment> {
        if direction == NavigateDirection_Parent {
            return Ok(Root { hwnd: self.hwnd }.into());
        }
        let s = state();
        let Some(pos) = s.nodes.iter().position(|n| n.key == self.key) else {
            return Err(not_available());
        };
        let sibling = match direction {
            NavigateDirection_NextSibling => s.nodes.get(pos + 1),
            NavigateDirection_PreviousSibling => pos.checked_sub(1).and_then(|p| s.nodes.get(p)),
            _ => None,
        };
        match sibling {
            Some(n) => Ok(item(self.hwnd, n.key)),
            None => none(),
        }
    }
    fn GetRuntimeId(&self) -> Result<*mut SAFEARRAY> {
        runtime_id([UiaAppendRuntimeId as i32, self.key as i32])
    }
    fn BoundingRectangle(&self) -> Result<UiaRect> {
        let r = node(self.hwnd, self.key)?.rect;
        Ok(UiaRect {
            left: f64::from(r.x),
            top: f64::from(r.y),
            width: f64::from(r.width),
            height: f64::from(r.height),
        })
    }
    fn GetEmbeddedFragmentRoots(&self) -> Result<*mut SAFEARRAY> {
        Ok(std::ptr::null_mut())
    }
    fn SetFocus(&self) -> Result<()> {
        node(self.hwnd, self.key)?;
        send(A11yAction::Focus(self.key));
        Ok(())
    }
    fn FragmentRoot(&self) -> Result<IRawElementProviderFragmentRoot> {
        Ok(Root { hwnd: self.hwnd }.into())
    }
}

impl IInvokeProvider_Impl for Item_Impl {
    fn Invoke(&self) -> Result<()> {
        if node(self.hwnd, self.key)?.role != A11yRole::Button {
            return Err(not_available());
        }
        send(A11yAction::Invoke(self.key));
        Ok(())
    }
}
