# 🌱 Calculadora de Volume de Vasos - Dioxus

Aplicações multiplataforma (Web, Desktop e Mobile) para calcular o volume de diferentes tipos de vasos de plantas, construídas com Dioxus.

## 📋 Descrição

Este projeto fornece interfaces gráficas modernas e interativas para calcular o volume interno de vasos de plantas com diversos formatos geométricos. Ideal para jardineiros, viveiristas e entusiastas que precisam determinar a quantidade de substrato necessária para seus vasos.

### Tipos de Vasos Suportados

- **Retangular**: Vaso com formato retangular (comprimento × largura × altura)
- **Cilíndrico**: Vaso cilíndrico (raio × altura)
- **Cone**: Vaso em formato cônico
- **Tronco de Cone**: Vaso cônico com topo cortado
- **Tronco de Cone Piramidal**: Variante piramidal do tronco de cone
- **Hemisférico**: Vaso com formato de meia esfera
- **Tronco Piramidal Retangular**: Pirâmide retangular com topo cortado
- **Polígono Regular**: Vaso com base em polígono regular

## 🎯 Funcionalidades

✨ **Cálculo Reativo** - Resultados atualizados automaticamente ao digitar
🔄 **Raio ou Diâmetro** - Escolha entre informar raio ou diâmetro nos campos circulares
📊 **Conversões Automáticas** - Resultados em cm³, litros e m³
🎨 **Interface Moderna** - Design responsivo e intuitivo
📱 **Multiplataforma** - Web, Desktop e Mobile a partir do mesmo código

## 📦 Estrutura do Projeto

```
dioxus/
├── packages/
│   ├── api/       # Lógica de cálculo de volumes (compartilhada)
│   ├── ui/        # Componentes UI reutilizáveis (Form, Navbar, etc.)
│   ├── web/       # Aplicação Web (WASM)
│   ├── desktop/   # Aplicação Desktop (Windows, Linux, macOS)
│   └── mobile/    # Aplicação Mobile (Android, iOS)
└── Cargo.toml     # Workspace principal
```

### Arquitetura

- **api**: Contém as funções puras de cálculo de volume
- **ui**: Componentes Dioxus compartilhados entre todas as plataformas
- **web/desktop/mobile**: Pontos de entrada específicos de cada plataforma

## 🚀 Como Executar

### Pré-requisitos

- [Rust](https://www.rust-lang.org/tools/install) instalado (versão 1.92 ou superior)
- [Dioxus CLI](https://dioxuslabs.com/learn/0.7/getting_started) instalado:
  ```bash
  cargo install dioxus-cli
  ```

### Executar Versão Web

No diretório `dioxus`, execute:

```bash
dx serve --package web
```

Acesse em: `http://localhost:8080`

### Executar Versão Desktop

```bash
dx serve --package desktop
```

### Executar Versão Mobile

Para Android:
```bash
dx serve --package mobile --android
```

Para iOS:
```bash
dx serve --package mobile --ios
```

**Nota**: Mobile requer configuração adicional de SDKs (Android Studio ou Xcode).

## 💡 Como Usar

1. Execute a aplicação desejada (web, desktop ou mobile)
2. Selecione o tipo de vaso no menu dropdown
3. **Para campos de raio**: escolha entre informar raio ou diâmetro usando os botões de opção
4. Informe as dimensões solicitadas (sempre em **centímetros**)
5. O volume é calculado **automaticamente** e exibido em:
   - **cm³** (centímetros cúbicos)
   - **litros**
   - **m³** (metros cúbicos)

### Recursos da Interface

- **Cálculo reativo**: Sem botão de calcular - o resultado atualiza conforme você digita
- **Persistência de valores**: Ao trocar de tipo de vaso, valores compatíveis são mantidos
- **Validação automática**: Só calcula quando todos os campos obrigatórios estão preenchidos
- **Descrições contextuais**: Cada campo exibe dicas sobre o que informar

## 📐 Fórmulas Utilizadas

**Nota**: Todas as entradas são em centímetros (cm) e os resultados são calculados em cm³ e convertidos automaticamente.

- **Retangular**: V = comprimento × largura × altura
- **Cilindro**: V = π × raio² × altura
- **Cone Completo**: V = (π × raio² × altura) / 3
- **Tronco de Cone**: V = (π × altura / 3) × (R² + R×r + r²)
  - R = raio maior (topo)
  - r = raio menor (base)
- **Tronco de Cone Piramidal**: Mesma fórmula do tronco de cone
- **Hemisfério**: V = (2/3) × π × raio³
- **Tronco Piramidal Retangular**: V = comprimento × largura × altura
- **Polígono Regular**: V = Área_base × altura
  - Perímetro = 2 × n × apótema × tan(π/n)
  - Área_base = Perímetro × apótema / 2

## 🛠️ Tecnologias

- **[Rust](https://www.rust-lang.org/)** - Linguagem de programação
- **[Dioxus](https://dioxuslabs.com/)** - Framework UI reativo e multiplataforma
- **WebAssembly (WASM)** - Para versão web
- **Signals** - Sistema reativo para estado da aplicação
- **use_memo** - Memoização para cálculos eficientes

## 🏗️ Compilar para Produção

### Web (WASM)

```bash
dx bundle --package web --release
```

Depois de gerar o binario:

```
dioxus/target/dx/web/release/web/
├──web
├──.manifest.json
└──public/
```

Para executar:
```bash
IP=0.0.0.0 PORT=8080 ./web
```

Os arquivos estarão em `target/dx/web/release/web/public/`

### Desktop

```bash
dx build --package desktop --windows --release
dx build --package desktop --linux --release
dx build --package desktop --macos --release
```

O executável estará em `target/release/`

### Mobile

```bash
dx build --package mobile --android --release
# ou
dx build --package mobile --ios --release
```

## 📝 Desenvolvimento

### Adicionar Novos Tipos de Vaso

1. Adicione a definição em `packages/ui/src/form.rs` no array `PLANT_POT_TYPES`
2. Defina os campos necessários como constantes `InputField`
3. Adicione o mapeamento em `get_fields_for_type()`
4. Implemente o cálculo em `calculate_volume()`

### Estilização

Os estilos estão em `packages/*/assets/*.css` para cada plataforma.

## 📄 Licença

Este projeto é de código aberto e está disponível para uso livre.

## 🤝 Contribuições

Contribuições são bem-vindas! Sinta-se à vontade para abrir issues ou pull requests.

---

**Desenvolvido com 🦀 Rust + ⚛️ Dioxus**
