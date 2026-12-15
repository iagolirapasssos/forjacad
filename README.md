<p align="center">
  <img src="apps/solidcraft-web/brand/icon-256.png" width="96" height="96" alt="ForjaCAD" />
</p>

<h1 align="center">ForjaCAD</h1>

<p align="center"><strong>CAD 3D paramétrico de código aberto, direto no navegador.</strong></p>

<p align="center">
  <a href="https://iagolirapasssos.github.io/forjacad/">Abrir no navegador</a>
</p>

O ForjaCAD é uma derivação (fork) do [SolidCraft](https://github.com/tangency-labs/solidcraft),
de Tangency Labs, feita a partir do commit `bc4acd7dd4` (dezembro de 2026). Ele não é afiliado,
patrocinado nem endossado pelos mantenedores do SolidCraft. O README original está em
[UPSTREAM-README.md](UPSTREAM-README.md).

## O que mudou em relação ao SolidCraft

O foco desta versão é a versão web não travar o navegador.

- **Verificação antes de carregar.** Antes de baixar e compilar o WebAssembly de ~200 MB, a página
  confere se o navegador tem WebAssembly e WebGPU ou WebGL2. Em celulares, tablets ou aparelhos que
  informam menos de 4 GB de memória, ela avisa e só continua se a pessoa escolher "Abrir mesmo
  assim", em vez de congelar a aba sem explicação (`apps/solidcraft-web/forja-init.js`).
- **Progresso real do download.** A tela de carregamento mostra quantos MB já foram baixados e uma
  barra de progresso, em vez de um logo parado.
- **Erro visível em vez de tela congelada.** Quando o app para por um erro interno (um "trap" do
  WebAssembly, falta de memória), aparece uma mensagem com botão "Recarregar"; os projetos
  guardados no navegador podem ser recuperados depois. Se a inicialização demorar demais, a página
  explica o que costuma ajudar.
- **Sombra no chão sem novos buffers de GPU a cada quadro.** A sombra projetada era refeita, com
  novos buffers de GPU, sempre que a cena era reconstruída (a cada quadro ao girar, arrastar ou
  animar), porque o cache comparava o endereço do objeto e não o conteúdo. Em WebGPU por software
  isso esgotava a memória e travava a aba (problema #32073 do SolidCraft). Agora o cache compara os
  valores, e o retângulo da sombra reaproveita o mesmo buffer
  (`crates/viewport-gpu/src/view/ground_shadow.rs`).
- **Sem estatísticas de uso.** A versão web do ForjaCAD é compilada sem o recurso de estatísticas
  anônimas de uso, para não enviar dados ao servidor do projeto original.
- **Entrada mais rápida.** A tela de carregamento não segura mais o app por 3,6 s depois que ele
  já está pronto.
- **Novo nome, logo e ícones.** A licença da marca do SolidCraft (LICENSE-BRAND) não permite
  distribuir uma versão modificada com o nome, o logo ou o ícone do SolidCraft. A interface e a
  página web usam o nome ForjaCAD, um logo desenhado do zero (`crates/look/src/glyphs.rs`) e ícones
  novos (`apps/solidcraft-web/brand`). Nomes internos de pacotes e de código (`solidcraft-*`)
  foram mantidos para facilitar acompanhar as atualizações do projeto original.
- **Publicação no GitHub Pages.** `.github/workflows/pages.yml` compila só o app web em um runner
  padrão do GitHub e publica o resultado. Os workflows do projeto original, que dependiam de
  runners pagos e de segredos dos mantenedores, foram retirados.

- **Criar peça ou montagem com IA.** Em Arquivo › "Criar peça ou montagem com IA…", você descreve
  o que quer, clica em **Copiar prompt**, cola em qualquer IA (ChatGPT, Gemini, Claude, DeepSeek…) e
  cola de volta o JSON que ela devolver. O ForjaCAD executa os comandos e monta o modelo; se um passo
  falhar, mostra o erro para você pedir a correção à IA. Nada é enviado pela rede pelo app.
- **Botão "Apoie o ForjaCAD".** Na barra do topo, em destaque, ao lado do botão de doação aos
  criadores originais do SolidCraft.

## Compilar

Instale Rust (a versão de `rust-toolchain.toml`) e o [trunk](https://trunkrs.dev), e rode:

```
cd apps/solidcraft-web
trunk build --release --public-url ./
```

O site fica em `dist/web`. A versão de computador continua funcionando com
`cargo run --release -p solidcraft`.

## Licença

O código é MIT OR Apache-2.0, como no projeto original ([LICENSE-MIT](LICENSE-MIT),
[LICENSE-APACHE](LICENSE-APACHE), [NOTICE](NOTICE)). O nome, o logo e os ícones do SolidCraft
continuam sob a [LICENSE-BRAND](LICENSE-BRAND) dos seus mantenedores. Os ícones de interface
(`crates/look/icons/design/svg`) também estão sob essa licença; antes de divulgar o ForjaCAD
amplamente, vale pedir autorização aos mantenedores do SolidCraft ou trocar esses ícones.
