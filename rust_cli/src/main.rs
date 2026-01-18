/**
 * App para calcular o volume de diferentes formas geométricas de vasos de plantas.
 *
 * IMPORTANTE: Todas as dimensões de entrada devem ser fornecidas em CENTÍMETROS (cm).
 * O resultado é calculado em litros.
 *
 * Vaso Retangular (Paralelepípedo): V = comprimento × largura × altura
 * Vaso Cilíndrico (Redondo): V = π × raio² × altura
 * Vaso em Tronco de Cone (Vaso de Flor Tradicional): V = (1/3) × π × altura × (raio_menor² + raio_menor × raio_maior + raio_maior²)
 */

use std::f64::consts::PI;
use std::io::{self, Write};

/// Tipo de vaso disponível para cálculo
#[derive(Debug)]
enum TipoVaso {
    Retangular,
    Cilindrico,
    TroncoCone,
    TroncoConePiramidal, // Vaso com bases quadradas
    Cone,                // Cone completo
    Hemisferio,          // Meia esfera
    TroncoPiramidalRetangular, // Bases retangulares não quadradas
    PoligonoRegular,     // Hexagonal, octagonal, etc.
}

/// Representa os erros possíveis da aplicação
#[derive(Debug)]
enum AppError {
    Io(io::Error),
    ParseError(String),
    InvalidValue(String),
}

impl From<io::Error> for AppError {
    fn from(error: io::Error) -> Self {
        AppError::Io(error)
    }
}

impl From<std::num::ParseFloatError> for AppError {
    fn from(error: std::num::ParseFloatError) -> Self {
        AppError::ParseError(format!("Erro ao converter número: {}", error))
    }
}

/// Lê uma linha do terminal e retorna como String
fn ler_entrada(prompt: &str) -> Result<String, AppError> {
    print!("{}", prompt);
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    Ok(input.trim().to_string())
}

/// Lê e valida um número decimal positivo
fn ler_numero(prompt: &str) -> Result<f64, AppError> {
    let input = ler_entrada(prompt)?;
    let numero: f64 = input.parse()?;

    if numero <= 0.0 {
        return Err(AppError::InvalidValue(
            "O valor deve ser maior que zero".to_string()
        ));
    }

    Ok(numero)
}

/// Calcula o volume de um vaso retangular
fn volume_vaso_retangular(comprimento: f64, largura: f64, altura: f64) -> f64 {
    comprimento * largura * altura / 1000.0
}

/// Calcula o volume de um vaso cilíndrico
fn volume_vaso_cilindrico(diametro: f64, altura: f64) -> f64 {
    let raio = diametro / 2.0;
    PI * raio.powi(2) * altura / 1000.0
}

/// Calcula o volume de um vaso em forma de tronco de cone
fn volume_vaso_tronco_cone(diametro_menor: f64, diametro_maior: f64, altura: f64) -> f64 {
    let raio_menor = diametro_menor / 2.0;
    let raio_maior = diametro_maior / 2.0;
    (1.0 / 3.0) * PI * altura * (raio_menor.powi(2) + raio_menor * raio_maior + raio_maior.powi(2)) / 1000.0
}

/// Calcula o volume de um vaso em forma de tronco de pirâmide (bases quadradas)
fn volume_vaso_tronco_piramidal(base_menor: f64, base_maior: f64, altura: f64) -> f64 {
    let area_menor = base_menor.powi(2);
    let area_maior = base_maior.powi(2);
    (1.0 / 3.0) * altura * (area_menor + (area_menor * area_maior).sqrt() + area_maior) / 1000.0
}

/// Calcula o volume de um vaso em forma de cone completo
fn volume_vaso_cone(diametro_base: f64, altura: f64) -> f64 {
    let raio = diametro_base / 2.0;
    (1.0 / 3.0) * PI * raio.powi(2) * altura / 1000.0
}

/// Calcula o volume de um vaso em forma de hemisfério (meia esfera)
fn volume_vaso_hemisferio(diametro: f64) -> f64 {
    let raio = diametro / 2.0;
    (2.0 / 3.0) * PI * raio.powi(3) / 1000.0
}

/// Calcula o volume de um tronco de pirâmide com bases retangulares (não quadradas)
fn volume_tronco_piramidal_retangular(
    comp_menor: f64, larg_menor: f64,
    comp_maior: f64, larg_maior: f64,
    altura: f64
) -> f64 {
    let area_menor = comp_menor * larg_menor;
    let area_maior = comp_maior * larg_maior;
    (1.0 / 3.0) * altura * (area_menor + (area_menor * area_maior).sqrt() + area_maior) / 1000.0
}

/// Calcula o volume de um vaso com base em polígono regular (hexagonal, octagonal, etc.)
fn volume_poligono_regular(num_lados: u32, lado_menor: f64, lado_maior: f64, altura: f64) -> f64 {
    // Área de um polígono regular: (n × lado² × cot(π/n)) / 4
    let angulo = PI / num_lados as f64;
    let cotangente = 1.0 / angulo.tan();

    let area_menor = (num_lados as f64 * lado_menor.powi(2) * cotangente) / 4.0;
    let area_maior = (num_lados as f64 * lado_maior.powi(2) * cotangente) / 4.0;

    (1.0 / 3.0) * altura * (area_menor + (area_menor * area_maior).sqrt() + area_maior) / 1000.0
}

/// Solicita e retorna o tipo de vaso escolhido pelo usuário
fn escolher_tipo_vaso() -> Result<TipoVaso, AppError> {
    println!("\nEscolha o tipo de vaso:");
    println!("1 - Vaso Retangular");
    println!("2 - Vaso Cilíndrico");
    println!("3 - Vaso em Tronco de Cone");
    println!("4 - Vaso em Tronco de Pirâmide (bases quadradas)");
    println!("5 - Vaso em Cone Completo");
    println!("6 - Vaso em Hemisfério (meia esfera)");
    println!("7 - Vaso em Tronco de Pirâmide Retangular (bases diferentes)");
    println!("8 - Vaso com Base Poligonal Regular (hexagonal, octagonal, etc.)");

    let escolha = ler_entrada("\nDigite o número da opção: ")?;

    match escolha.as_str() {
        "1" => Ok(TipoVaso::Retangular),
        "2" => Ok(TipoVaso::Cilindrico),
        "3" => Ok(TipoVaso::TroncoCone),
        "4" => Ok(TipoVaso::TroncoConePiramidal),
        "5" => Ok(TipoVaso::Cone),
        "6" => Ok(TipoVaso::Hemisferio),
        "7" => Ok(TipoVaso::TroncoPiramidalRetangular),
        "8" => Ok(TipoVaso::PoligonoRegular),
        _ => Err(AppError::InvalidValue("Opção inválida".to_string())),
    }
}

/// Processa o cálculo do vaso retangular
fn processar_vaso_retangular() -> Result<f64, AppError> {
    println!("\n=== Vaso Retangular ===");
    let comprimento = ler_numero("Comprimento (cm): ")?;
    let largura = ler_numero("Largura (cm): ")?;
    let altura = ler_numero("Altura (cm): ")?;

    Ok(volume_vaso_retangular(comprimento, largura, altura))
}

/// Processa o cálculo do vaso cilíndrico
fn processar_vaso_cilindrico() -> Result<f64, AppError> {
    println!("\n=== Vaso Cilíndrico ===");
    let diametro = ler_numero("Diâmetro (cm): ")?;
    let altura = ler_numero("Altura (cm): ")?;

    Ok(volume_vaso_cilindrico(diametro, altura))
}

/// Processa o cálculo do vaso em tronco de cone
fn processar_vaso_tronco_cone() -> Result<f64, AppError> {
    println!("\n=== Vaso em Tronco de Cone ===");
    let diametro_menor = ler_numero("Diâmetro menor (base inferior) (cm): ")?;
    let diametro_maior = ler_numero("Diâmetro maior (base superior) (cm): ")?;
    let altura = ler_numero("Altura (cm): ")?;

    Ok(volume_vaso_tronco_cone(diametro_menor, diametro_maior, altura))
}

/// Processa o cálculo do vaso em tronco de pirâmide
fn processar_vaso_tronco_piramidal() -> Result<f64, AppError> {
    println!("\n=== Vaso em Tronco de Pirâmide (bases quadradas) ===");
    let lado_menor = ler_numero("Lado da base menor (inferior) (cm): ")?;
    let lado_maior = ler_numero("Lado da base maior (superior) (cm): ")?;
    let altura = ler_numero("Altura (cm): ")?;

    Ok(volume_vaso_tronco_piramidal(lado_menor, lado_maior, altura))
}

/// Processa o cálculo do vaso em cone completo
fn processar_vaso_cone() -> Result<f64, AppError> {
    println!("\n=== Vaso em Cone Completo ===");
    let diametro = ler_numero("Diâmetro da base (cm): ")?;
    let altura = ler_numero("Altura (cm): ")?;

    Ok(volume_vaso_cone(diametro, altura))
}

/// Processa o cálculo do vaso em hemisfério
fn processar_vaso_hemisferio() -> Result<f64, AppError> {
    println!("\n=== Vaso em Hemisfério (meia esfera) ===");
    let diametro = ler_numero("Diâmetro (cm): ")?;

    Ok(volume_vaso_hemisferio(diametro))
}

/// Processa o cálculo do tronco de pirâmide retangular
fn processar_tronco_piramidal_retangular() -> Result<f64, AppError> {
    println!("\n=== Vaso em Tronco de Pirâmide Retangular ===");
    println!("Base MENOR (inferior):");
    let comp_menor = ler_numero("  Comprimento (cm): ")?;
    let larg_menor = ler_numero("  Largura (cm): ")?;
    println!("Base MAIOR (superior):");
    let comp_maior = ler_numero("  Comprimento (cm): ")?;
    let larg_maior = ler_numero("  Largura (cm): ")?;
    let altura = ler_numero("Altura (cm): ")?;

    Ok(volume_tronco_piramidal_retangular(
        comp_menor, larg_menor,
        comp_maior, larg_maior,
        altura
    ))
}

/// Processa o cálculo do vaso com base poligonal regular
fn processar_poligono_regular() -> Result<f64, AppError> {
    println!("\n=== Vaso com Base Poligonal Regular ===");
    println!("Exemplos: 6 lados = hexágono, 8 lados = octógono");

    let input = ler_entrada("Número de lados (6, 8, etc.): ")?;
    let num_lados: u32 = input.parse()
        .map_err(|_| AppError::ParseError("Número de lados inválido".to_string()))?;

    if num_lados < 3 {
        return Err(AppError::InvalidValue("Deve ter pelo menos 3 lados".to_string()));
    }

    let lado_menor = ler_numero("Lado da base menor (inferior) (cm): ")?;
    let lado_maior = ler_numero("Lado da base maior (superior) (cm): ")?;
    let altura = ler_numero("Altura (cm): ")?;

    Ok(volume_poligono_regular(num_lados, lado_menor, lado_maior, altura))
}

/// Executa o cálculo baseado no tipo de vaso escolhido
fn calcular_volume(tipo: TipoVaso) -> Result<f64, AppError> {
    match tipo {
        TipoVaso::Retangular => processar_vaso_retangular(),
        TipoVaso::Cilindrico => processar_vaso_cilindrico(),
        TipoVaso::TroncoCone => processar_vaso_tronco_cone(),
        TipoVaso::TroncoConePiramidal => processar_vaso_tronco_piramidal(),
        TipoVaso::Cone => processar_vaso_cone(),
        TipoVaso::Hemisferio => processar_vaso_hemisferio(),
        TipoVaso::TroncoPiramidalRetangular => processar_tronco_piramidal_retangular(),
        TipoVaso::PoligonoRegular => processar_poligono_regular(),
    }
}

fn main() {
    println!("========================================");
    println!("Calculadora de Volume de Vasos de Plantas");
    println!("========================================");
    println!("Todas as medidas devem ser em centímetros (cm)");

    loop {
        let resultado = (|| -> Result<(), AppError> {
            let tipo_vaso = escolher_tipo_vaso()?;
            let volume = calcular_volume(tipo_vaso)?;

            println!("\n✓ Volume calculado: {:.2} litros", volume);
            Ok(())
        })();

        if let Err(erro) = resultado {
            match erro {
                AppError::Io(e) => eprintln!("\n✗ Erro de entrada/saída: {}", e),
                AppError::ParseError(msg) => eprintln!("\n✗ Erro ao processar entrada: {}", msg),
                AppError::InvalidValue(msg) => eprintln!("\n✗ Valor inválido: {}", msg),
            }
        }

        println!("\n========================================");
        match ler_entrada("Deseja calcular outro vaso? (s/n): ") {
            Ok(resposta) => {
                if !resposta.eq_ignore_ascii_case("s") && !resposta.eq_ignore_ascii_case("sim") {
                    println!("\nEncerrando. Obrigado por usar a calculadora!");
                    break;
                }
            }
            Err(_) => break,
        }
        println!();
    }
}
