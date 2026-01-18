# 🌱 Calculadora de Volume de Vasos

Aplicativo CLI em Rust para calcular o volume de diferentes tipos de vasos de plantas de forma rápida e precisa.

### Tipos de Vasos Suportados

- **Retangular**: Vaso com formato retangular (comprimento × largura × altura)
- **Cilíndrico**: Vaso cilíndrico (raio × altura)
- **Cone**: Vaso em formato cônico
- **Tronco de Cone**: Vaso cônico com topo cortado
- **Tronco de Cone Piramidal**: Variante piramidal do tronco de cone
- **Hemisférico**: Vaso com formato de meia esfera
- **Tronco Piramidal Retangular**: Pirâmide retangular com topo cortado
- **Polígono Regular**: Vaso com base em polígono regular

## 🚀 Como Executar

### Pré-requisitos

- [Rust](https://www.rust-lang.org/tools/install) instalado (versão 1.70 ou superior)

### Executar o Aplicativo

No diretório `rust_cli`, execute:

```bash
cargo run
```

### Compilar para Produção

Para compilar uma versão otimizada:

```bash
cargo build --release
```

O executável estará disponível em `target/release/volume-vaso-planta` (ou `volume-vaso-planta.exe` no Windows).

## 💡 Como Usar

1. Execute o aplicativo com `cargo run`
2. Selecione o tipo de vaso desejado
3. Informe as dimensões solicitadas (sempre em **centímetros**)
4. O volume será calculado e exibido em **litros**

## 📐 Fórmulas Utilizadas

**Nota**: Todas as entradas são em centímetros (cm) e o resultado é convertido para litros (1 litro = 1000 cm³).

- **Retangular**: V = comprimento × largura × altura
- **Cilindro**: V = π × raio² × altura
  - O aplicativo solicita o diâmetro e converte para raio internamente
- **Cone Completo**: V = (π × raio² × altura) / 3
- **Tronco de Cone**: V = (π × altura / 3) × (r₁² + r₁×r₂ + r₂²)
  - r₁ = raio menor (base inferior)
  - r₂ = raio maior (base superior)
- **Tronco de Pirâmide (bases quadradas)**: V = (altura / 3) × (A₁ + √(A₁×A₂) + A₂)
  - A₁ = área da base menor (lado²)
  - A₂ = área da base maior (lado²)
- **Hemisfério**: V = (2/3) × π × raio³
- **Tronco de Pirâmide Retangular**: V = (altura / 3) × (A₁ + √(A₁×A₂) + A₂)
  - A₁ = comprimento₁ × largura₁ (base menor)
  - A₂ = comprimento₂ × largura₂ (base maior)
- **Polígono Regular**: V = (altura / 3) × (A₁ + √(A₁×A₂) + A₂)
  - Área de polígono regular: A = (n × lado² × cot(π/n)) / 4
  - n = número de lados

## 🛠️ Tecnologias

- **Rust** - Linguagem de programação

## 📝 Licença

Este projeto é de código aberto e está disponível para uso livre.

## 🤝 Contribuições

Contribuições são bem-vindas! Sinta-se à vontade para abrir issues ou pull requests.

---

**Desenvolvido com 🦀 Rust**
