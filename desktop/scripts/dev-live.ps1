<#
.SYNOPSIS
  Live development loop: rebuilds WinMcDock when the source changes and restarts the running Dock
  with the new build, so changes show up on the screen within seconds.

.DESCRIPTION
  - Watches desktop/src, desktop/ui, desktop/assets, build.rs and Cargo.toml (1 s scan of write times).
  - After a quiet period (debounce), runs `cargo build --profile dev-live` (optimized, no LTO, incremental). A failed build keeps the current Dock running.
  - On success, copies the exe to %LOCALAPPDATA%\WinMcDock\dev-live\ and restarts only that copy.
    Running a copy keeps target\dev-live\windock.exe unlocked, so cargo can always overwrite it.
  - -NoBuild: only restarts when someone else (another terminal or an agent) produces a new release exe.
  - Ctrl+C stops the loop. The Dock keeps running; close it from the tray (Sair).

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File desktop\scripts\dev-live.ps1
  powershell -ExecutionPolicy Bypass -File desktop\scripts\dev-live.ps1 -NoBuild
#>
param(
    [switch]$NoBuild,
    [int]$DebounceMs = 2500
)

$ErrorActionPreference = 'Stop'
$desktop = Split-Path $PSScriptRoot -Parent
$releaseExe = Join-Path $desktop 'target\release\windock.exe'
# -NoBuild follows the release exe that agents produce; the build loop uses the faster dev-live profile.
$builtExe = if ($NoBuild) { $releaseExe } else { Join-Path $desktop 'target\dev-live\windock.exe' }
$runDir = Join-Path $env:LOCALAPPDATA 'WinMcDock\dev-live'
$runExe = Join-Path $runDir 'windock.exe'
New-Item -ItemType Directory -Force $runDir | Out-Null

# GNU toolchain (ADR-017): MinGW from Scoop must be on PATH for the build.
$mingw = Join-Path $env:USERPROFILE 'scoop\apps\mingw\current\bin'
if (Test-Path $mingw) { $env:PATH = "$mingw;$env:PATH" }

function Write-Step([string]$text, [string]$color = 'Gray') {
    Write-Host ("[{0:HH:mm:ss}] {1}" -f (Get-Date), $text) -ForegroundColor $color
}

function Restart-Dock([string]$message = 'Dock reiniciada com o build novo.') {
    $src = if (Test-Path $builtExe) { $builtExe } elseif (Test-Path $releaseExe) { $releaseExe } else { $null }
    if (-not $src) { Write-Step 'Nenhum exe ainda (o primeiro build precisa passar).' Yellow; return }
    # Only the dev-live copy is stopped; agent test runs and other copies are left alone.
    Get-Process windock -ErrorAction SilentlyContinue |
        Where-Object { $_.Path -and ($_.Path -ieq $runExe) } |
        ForEach-Object { Stop-Process -Id $_.Id -Force; $_.WaitForExit(5000) | Out-Null }
    Copy-Item $src $runExe -Force
    Start-Process -FilePath $runExe -WorkingDirectory $runDir | Out-Null
    Write-Step $message Green
}

function Invoke-Build {
    Write-Step 'Compilando (perfil dev-live: otimizado, incremental)...' Cyan
    Push-Location $desktop
    try {
        # cmd merges cargo's stderr into stdout; in PowerShell 5.1 a native `2>&1` turns progress lines into errors.
        # Lines are streamed so progress ("Compiling", "Blocking", errors) shows while it runs.
        $shown = 0
        $inError = $false
        & cmd.exe /d /c "cargo build --profile dev-live 2>&1" | ForEach-Object {
            $line = "$_"
            if ($line -match '^\s*(Compiling winmcdock|Blocking|Finished)') { Write-Host "    $($line.Trim())" -ForegroundColor DarkGray; return }
            # Warnings also print "-->" locations; only show the ones that belong to an error.
            if ($line -match '^error') { $inError = $true } elseif ($line -match '^warning') { $inError = $false }
            if ($inError -and $line -match '^error|^\s+-->' -and $shown -lt 15) { Write-Host "    $line" -ForegroundColor Red; $shown++ }
        }
        return ($LASTEXITCODE -eq 0)
    } finally { Pop-Location }
}

$lastStamp = if (Test-Path $builtExe) { (Get-Item $builtExe).LastWriteTimeUtc } else { [datetime]::MinValue }

if ($NoBuild) {
    Write-Step "Modo -NoBuild: reinicia quando $builtExe mudar." Cyan
    Restart-Dock
    while ($true) {
        Start-Sleep -Seconds 2
        if (-not (Test-Path $builtExe)) { continue }
        $item = Get-Item $builtExe
        if ($item.LastWriteTimeUtc -ne $lastStamp) {
            # Wait until the linker has finished writing (size stable).
            $size = $item.Length; Start-Sleep -Seconds 1
            if ((Get-Item $builtExe).Length -ne $size) { continue }
            $lastStamp = (Get-Item $builtExe).LastWriteTimeUtc
            Restart-Dock
        }
    }
}

function Get-SourceStamp {
    # Newest write time among the sources; a full scan of ~200 small files costs a few ms.
    $paths = @('src', 'ui', 'assets') | ForEach-Object { Join-Path $desktop $_ } | Where-Object { Test-Path $_ }
    $files = @(Get-ChildItem -Path $paths -Recurse -File -ErrorAction SilentlyContinue)
    $files += @('build.rs', 'Cargo.toml') | ForEach-Object { Get-Item (Join-Path $desktop $_) -ErrorAction SilentlyContinue }
    ($files | Measure-Object -Property LastWriteTimeUtc -Maximum).Maximum
}

Write-Step 'Observando desktop\src, ui, assets, build.rs e Cargo.toml. Ctrl+C para parar.' Cyan
if (Invoke-Build) { Restart-Dock } else {
    Write-Step 'Build falhou (código em edição); aguardando a próxima mudança.' Yellow
    Restart-Dock 'Dock aberta com o último exe que compilou.'
}
$seen = Get-SourceStamp

while ($true) {
    Start-Sleep -Seconds 1
    $now = Get-SourceStamp
    if ($now -eq $seen) { continue }
    # Debounce: wait until edits stop for a moment (agents often save several files in a row).
    do {
        $seen = $now
        Start-Sleep -Milliseconds $DebounceMs
        $now = Get-SourceStamp
    } while ($now -ne $seen)
    if (Invoke-Build) { Restart-Dock } else { Write-Step 'Build falhou; a Dock atual continua rodando.' Red }
}
