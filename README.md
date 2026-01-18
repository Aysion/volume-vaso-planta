# 🌱 Calculadora de Volume de Vasos

Projeto educacional para calcular volumes de vasos de plantas implementado em múltiplas tecnologias e plataformas.

## 🎯 Sobre o Projeto

Este é um **projeto de estudos** que implementa a mesma funcionalidade - calcular volumes de diferentes tipos de vasos de plantas - usando diferentes tecnologias, frameworks e abordagens. O objetivo é aprender e comparar diferentes stacks de desenvolvimento através de um problema prático do mundo real.

### Por que Múltiplas Implementações?

Cada versão deste projeto serve como:

- 📚 **Aprendizado prático** de diferentes tecnologias
- 🔄 **Comparação** de abordagens (CLI vs GUI, nativo vs web)
- 🛠️ **Experimentação** com diferentes patterns e arquiteturas
- 📖 **Referência** para futuros projetos

### Problema a Resolver

Jardineiros e viveiristas frequentemente precisam calcular quanto substrato é necessário para preencher vasos de diferentes formatos. Este projeto resolve isso calculando volumes de 8 tipos diferentes de vasos:

- **Retangular**: Vaso com formato retangular (comprimento × largura × altura)
- **Cilíndrico**: Vaso cilíndrico (raio × altura)
- **Cone**: Vaso em formato cônico
- **Tronco de Cone**: Vaso cônico com topo cortado
- **Tronco de Cone Piramidal**: Variante piramidal do tronco de cone
- **Hemisférico**: Vaso com formato de meia esfera
- **Tronco Piramidal Retangular**: Pirâmide retangular com topo cortado
- **Polígono Regular**: Vaso com base em polígono regular

## 🗂️ Implementações Disponíveis

### 1. CLI em Rust Puro (`rust_cli/`)

**Status**: ✅ Completo

Interface de linha de comando simples e eficiente.

```bash
cd rust_cli
cargo run
```

**Características**:
- ⚡ Extremamente leve e rápido
- 📝 Entrada/saída via terminal
- 🎯 Foco em simplicidade e performance
- 📦 Zero dependências externas (apenas stdlib)

[📖 Documentação completa](rust_cli/README.md)

---

### 2. Multiplataforma com Dioxus (`dioxus/`)

**Status**: ✅ Completo

Aplicações com interface gráfica para Web, Desktop e Mobile.

```bash
cd dioxus
dx serve --package web
```

**Características**:
- 🌐 **Web** (WASM): Roda no navegador
- 🖥️ **Desktop**: Windows, Linux, macOS
- 📱 **Mobile**: Android e iOS
- ⚛️ Interface reativa (cálculo em tempo real)
- 🎨 UI moderna e responsiva
- 🔄 Opção raio/diâmetro para campos circulares

[📖 Documentação completa](dioxus/README.md)

---

### 3. Outras Implementações (Planejadas)

Este projeto continuará crescendo com novas implementações:

- 🌐 **Web com Yew** - Outro framework Rust para WebAssembly
- 🖥️ **Desktop com Tauri** - App desktop leve com frontend web
- 🐍 **Python CLI** - Comparação com linguagem interpretada
- 🟦 **TypeScript/Node.js** - Versão JavaScript/TypeScript
- 🎮 **TUI (Terminal UI)** - Interface de terminal interativa com `ratatui`
- 📊 **API REST** - Serviço web para cálculos
- 🤖 **Bot do Telegram** - Interface via chatbot

> Cada nova implementação será adicionada para explorar diferentes aspectos do desenvolvimento de software.

## 📐 Fórmulas Matemáticas

Todas as implementações utilizam as mesmas fórmulas geométricas:

| Tipo | Fórmula |
|------|---------|
| **Retangular** | V = comprimento × largura × altura |
| **Cilíndrico** | V = π × r² × h |
| **Cone** | V = (π × r² × h) / 3 |
| **Tronco de Cone** | V = (π × h / 3) × (R² + R×r + r²) |
| **Hemisfério** | V = (2/3) × π × r³ |
| **Polígono Regular** | V = Área_base × altura |

## 🛠️ Tecnologias Utilizadas

### Atual
- **Rust** - Performance e segurança
- **Dioxus** - Framework UI reativo multiplataforma
- **WebAssembly** - Rust no navegador

### Planejadas
- Yew, Tauri, Python, TypeScript, Ratatui, Axum, e mais...

## 📊 Comparação das Implementações

| Aspecto | Rust CLI | Dioxus Multi |
|---------|----------|--------------|
| **Tamanho** | ~50 KB | ~2 MB (WASM) |
| **Startup** | Instantâneo | < 1s |
| **Plataformas** | Terminal | Web/Desktop/Mobile |
| **UX** | Textual | Gráfica |
| **Cálculo** | Manual | Reativo |
| **Uso de Memória** | Mínimo | Moderado |
| **Complexidade** | Baixa | Média |

## 🚀 Quick Start

### Para Desenvolvedores

```bash
# Clone o repositório
git clone https://github.com/Aysion/volume-vaso-planta.git
cd volume-vaso-planta

# Opção 1: CLI em Rust
cd rust_cli
cargo run

# Opção 2: Interface Web
cd dioxus
cargo install dioxus-cli
dx serve --package web
```

### Para Usuários

Cada implementação tem seu próprio README com instruções detalhadas:
- [CLI Rust](rust_cli/README.md)
- [Dioxus (Web/Desktop/Mobile)](dioxus/README.md)

## 📁 Estrutura do Projeto

```
volume-vaso-planta/
├── README.md              # Este arquivo
├── rust_cli/              # Implementação CLI em Rust
│   ├── src/main.rs
│   ├── Cargo.toml
│   └── README.md
└── dioxus/                # Implementação Dioxus multiplataforma
    ├── packages/
    │   ├── api/          # Lógica de cálculo compartilhada
    │   ├── ui/           # Componentes UI reutilizáveis
    │   ├── web/          # App Web (WASM)
    │   ├── desktop/      # App Desktop
    │   └── mobile/       # App Mobile
    ├── Cargo.toml
    └── README.md
```

## 🎓 Objetivos de Aprendizado

Este projeto explora:

- ✅ **Arquitetura de software**: Separação de lógica e UI
- ✅ **Multiplataforma**: Mesmo código, várias plataformas
- ✅ **Rust avançado**: Traits, generics, error handling
- ✅ **UI reativa**: Sistema de signals e memoização
- ✅ **WebAssembly**: Rust no navegador
- ✅ **Gestão de workspace**: Múltiplos pacotes coordenados
- 🔄 **Diferentes paradigmas**: Imperativo vs declarativo
- 🔄 **Performance**: Benchmarking entre implementações

## 🤝 Contribuindo

Como este é um projeto de estudos, contribuições são bem-vindas! Ideias:

- 🐛 Correções de bugs
- ✨ Novos tipos de vasos
- 🌍 Novas implementações em outras linguagens/frameworks
- 📖 Melhorias na documentação
- 🎨 Melhorias de UI/UX
- 🧪 Testes automatizados

## 📝 Licença

Código aberto e livre para uso educacional.

## 🙏 Agradecimentos

Este projeto é uma jornada de aprendizado contínuo. Inspirado pela necessidade real de calcular volumes para jardinagem e pelo desejo de explorar diferentes tecnologias.

---

**Desenvolvido com 🦀 Rust e muito ☕ café**

*Um problema simples, múltiplas soluções - aprendendo na prática!*
