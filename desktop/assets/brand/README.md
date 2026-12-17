# Ícone do aplicativo

| Arquivo | Conteúdo |
|---|---|
| `windock.ico` | Ícone do `windock.exe`: 16, 20, 24, 32, 48 e 256 px, fundo transparente |
| `icon-256.png` | Cópia em 256 px para conferência visual |

Origem: `assets/references/identidade/Ícone Pixelado de Janela Azul Brilhante-1.png` (marca pixel art
aprovada; o arquivo original não é alterado).

Como foi gerado (Python 3 + Pillow 13, script `make_icon.py` mantido fora do repositório):

```text
python -I make_icon.py "<repo>/assets/references/identidade/Ícone Pixelado de Janela Azul Brilhante-1.png" "<repo>/desktop/assets/brand"
```

O que o script faz:

1. Separa o símbolo (os três ladrilhos, os raios e a base) do fundo preto e do halo com uma chave de
   brilho: só ficam os pixels de preenchimento claro ou azul intenso. Na faixa dos raios a chave é mais
   estrita (azul ≥ `0xF8`), porque entre eles o halo chega a `0xEF`.
2. Para cada tamanho, reduz o símbolo sobre uma grade limpa por cobertura de área. Cada pixel de saída
   fica opaco se mais de metade da área de origem é símbolo, com a cor média só dos pixels do símbolo.
   Não há borrão nem meio-tom de borda, o que preserva o pixel art.
3. Abaixo de 48 px os raios saem, porque viram borrão.
4. Aplica um contorno de 1 px (4 px no tamanho 256) na cor escura da própria arte (`#111C2A`). Ele
   mantém os ladrilhos brancos legíveis sobre a barra clara do Windows.

O `build.rs` embute o `.ico` e o manifesto de `desktop/assets/windows/` no executável com o `windres` do
MinGW.
