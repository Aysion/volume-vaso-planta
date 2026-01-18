use dioxus::prelude::*;
use std::collections::HashMap;
use std::f64::consts::PI;

#[derive(Clone, PartialEq)]
struct PlantPotType {
    name: &'static str,
    label: &'static str,
    description: &'static str,
}

// Mapeamento dos tipos de vasos
const PLANT_POT_TYPES: &[PlantPotType] = &[
    PlantPotType {
        name: "Retangular",
        label: "Retangular",
        description: "Vaso com formato retangular, definido por comprimento, largura e altura.",
    },
    PlantPotType {
        name: "Cilindrico",
        label: "Cilindrico",
        description: "Vaso com formato cilíndrico, definido por raio e altura.",
    },
    PlantPotType {
        name: "Cone",
        label: "Cone",
        description: "Vaso em formato de cone, definido por raio e altura.",
    },
    PlantPotType {
        name: "TroncoCone",
        label: "Tronco Cone",
        description: "Vaso em formato de tronco de cone, definido por raios maior e menor, e altura.",
    },
    PlantPotType {
        name: "TroncoConePiramidal",
        label: "Tronco Cone Piramidal",
        description: "Vaso em formato de tronco de cone piramidal, definido por raios maior e menor, e altura.",
    },
    PlantPotType {
        name: "Hemisferio",
        label: "Hemisferio",
        description: "Vaso em formato hemisférico, definido por raio.",
    },
    PlantPotType {
        name: "TroncoPiramidalRetangular",
        label: "Tronco Piramidal Retangular",
        description: "Vaso em formato de tronco piramidal retangular, definido por comprimento, largura e altura.",
    },
    PlantPotType {
        name: "PoligonoRegular",
        label: "Poligono Regular",
        description: "Vaso com base em polígono regular, definido por número de lados, apótema e altura.",
    },
];

#[derive(Clone, PartialEq)]
struct InputField {
    id: &'static str,
    name: &'static str,
    label: &'static str,
    description: &'static str,
    has_diameter_option: bool,
}

impl InputField {
    const fn new(
        id: &'static str,
        name: &'static str,
        label: &'static str,
        description: &'static str
    ) -> Self {
        Self { id, name, label, description, has_diameter_option: false }
    }

    const fn with_diameter(
        id: &'static str,
        name: &'static str,
        label: &'static str,
        description: &'static str
    ) -> Self {
        Self { id, name, label, description, has_diameter_option: true }
    }
}

// Definição de campos comuns
const COMPRIMENTO: InputField = InputField::new(
    "f_length",
    "comprimento",
    "Comprimento: ",
    "Medida da maior dimensão horizontal do vaso (em cm)"
);
const LARGURA: InputField = InputField::new(
    "f_width",
    "largura",
    "Largura: ",
    "Medida da menor dimensão horizontal do vaso (em cm)"
);
const ALTURA: InputField = InputField::new(
    "f_height",
    "altura",
    "Altura: ",
    "Medida vertical do vaso, da base até o topo (em cm)"
);
const RAIO: InputField = InputField::with_diameter(
    "f_radius",
    "raio",
    "Raio: ",
    "Distância do centro até a borda circular do vaso (em cm)"
);
const RAIO_MAIOR: InputField = InputField::with_diameter(
    "f_radius_major",
    "raio_maior",
    "Raio Maior: ",
    "Raio do topo do vaso (em cm)"
);
const RAIO_MENOR: InputField = InputField::with_diameter(
    "f_radius_minor",
    "raio_menor",
    "Raio Menor: ",
    "Raio da base do vaso (em cm)"
);
const LADOS: InputField = InputField::new(
    "f_sides",
    "lados",
    "Número de Lados: ",
    "Quantidade de lados do polígono (ex: 6 para hexágono)"
);
const APOTEMA: InputField = InputField::new(
    "f_apothem",
    "apotema",
    "Apótema: ",
    "Distância do centro do polígono até o meio de um lado (em cm)"
);

fn get_fields_for_type(type_name: &str) -> &'static [InputField] {
    match type_name {
        "Retangular" => &[COMPRIMENTO, LARGURA, ALTURA],
        "Cilindrico" => &[RAIO, ALTURA],
        "Cone" => &[RAIO, ALTURA],
        "TroncoCone" => &[RAIO_MAIOR, RAIO_MENOR, ALTURA],
        "TroncoConePiramidal" => &[RAIO_MAIOR, RAIO_MENOR, ALTURA],
        "Hemisferio" => &[RAIO],
        "TroncoPiramidalRetangular" => &[COMPRIMENTO, LARGURA, ALTURA],
        "PoligonoRegular" => &[LADOS, APOTEMA, ALTURA],
        _ => &[],
    }
}

fn calculate_volume(type_name: &str, values: &HashMap<String, f64>) -> Option<f64> {
    match type_name {
        "Retangular" => {
            let c = values.get("comprimento")?;
            let l = values.get("largura")?;
            let h = values.get("altura")?;
            Some(c * l * h)
        }
        "Cilindrico" => {
            let r = values.get("raio")?;
            let h = values.get("altura")?;
            Some(PI * r * r * h)
        }
        "Cone" => {
            let r = values.get("raio")?;
            let h = values.get("altura")?;
            Some((PI * r * r * h) / 3.0)
        }
        "TroncoCone" | "TroncoConePiramidal" => {
            let r1 = values.get("raio_maior")?;
            let r2 = values.get("raio_menor")?;
            let h = values.get("altura")?;
            Some(((PI * h) / 3.0) * (r1 * r1 + r1 * r2 + r2 * r2))
        }
        "Hemisferio" => {
            let r = values.get("raio")?;
            Some((2.0 / 3.0) * PI * r * r * r)
        }
        "TroncoPiramidalRetangular" => {
            let c = values.get("comprimento")?;
            let l = values.get("largura")?;
            let h = values.get("altura")?;
            Some(c * l * h)
        }
        "PoligonoRegular" => {
            let n = values.get("lados")?;
            let a = values.get("apotema")?;
            let h = values.get("altura")?;
            // Perímetro = 2 * n * a * tan(π/n), Área base = Perímetro * apótema / 2
            let perimetro = 2.0 * n * a * (PI / n).tan();
            let area_base = perimetro * a / 2.0;
            Some(area_base * h)
        }
        _ => None,
    }
}

#[component]
fn InputGroup(field: InputField, mut values: Signal<HashMap<String, f64>>) -> Element {
    let mut use_diameter = use_signal(|| false);

    // Sincroniza o valor do input com o HashMap
    let current_value = values.read().get(field.name).copied().unwrap_or(0.0);
    let display_value = if current_value > 0.0 {
        if use_diameter() && field.has_diameter_option {
            (current_value * 2.0).to_string()
        } else {
            current_value.to_string()
        }
    } else {
        String::new()
    };

    let label_text = if use_diameter() && field.has_diameter_option {
        field.label.replace("Raio", "Diâmetro")
    } else {
        field.label.to_string()
    };

    let description_text = if use_diameter() && field.has_diameter_option {
        field.description.replace("centro até a borda", "extremo ao extremo passando pelo centro")
            .replace("Raio", "Diâmetro")
    } else {
        field.description.to_string()
    };

    rsx! {
        div {
            class: "input-group",
            if field.has_diameter_option {
                div {
                    style: "display: flex; gap: 10px; margin-bottom: 5px;",
                    label {
                        style: "display: flex; align-items: center; gap: 5px; cursor: pointer;",
                        input {
                            r#type: "radio",
                            name: "mode_{field.name}",
                            checked: !use_diameter(),
                            onchange: move |_| use_diameter.set(false)
                        }
                        "Raio"
                    }
                    label {
                        style: "display: flex; align-items: center; gap: 5px; cursor: pointer;",
                        input {
                            r#type: "radio",
                            name: "mode_{field.name}",
                            checked: use_diameter(),
                            onchange: move |_| use_diameter.set(true)
                        }
                        "Diâmetro"
                    }
                }
            }
            label { r#for: "{field.id}", "{label_text}" }
            input {
                id: "{field.id}",
                r#type: "number",
                name: "{field.name}",
                step: "0.1",
                placeholder: "0",
                title: "{description_text}",
                value: "{display_value}",
                oninput: move |event| {
                    let val = event.value();

                    // Atualiza o HashMap com o valor parseado
                    if let Ok(mut num) = val.parse::<f64>() {
                        if num > 0.0 {
                            // Se usar diâmetro, converte para raio antes de armazenar
                            if use_diameter() && field.has_diameter_option {
                                num = num / 2.0;
                            }
                            values.write().insert(field.name.to_string(), num);
                        } else {
                            values.write().remove(field.name);
                        }
                    } else {
                        values.write().remove(field.name);
                    }
                }
            }
            small { class: "field-description", "{description_text}" }
        }
    }
}

#[component]
pub fn Form() -> Element {
    let mut selected_type = use_signal(|| "Retangular".to_string());
    let input_values = use_signal(|| HashMap::<String, f64>::new());

    // Calcula o volume reativamente sempre que os valores ou o tipo mudar
    let volume = use_memo(move || {
        calculate_volume(&selected_type(), &input_values())
    });

    rsx! {
        document::Link { rel: "stylesheet", href: asset!("/assets/styling/form.css") }
        h1 { "Calculadora de Volume de Vasos" }
        div {
            id: "form",
            div {
                class: "input-group",
                label { r#for: "f_type_plant_pot", "Tipo de Vaso: " }
                select {
                    name: "f_type_plant_pot",
                    onchange: move |event| {
                        selected_type.set(event.value());
                    },
                    {PLANT_POT_TYPES.iter().map(|pot_type| {
                        rsx! {
                            option {
                                value: "{pot_type.name}",
                                "{pot_type.label}"
                            }
                        }
                    })}
                }
                small {
                    class: "field-description",
                    {
                        PLANT_POT_TYPES
                            .iter()
                            .find(|pot_type| pot_type.name == selected_type().as_str())
                            .map_or("", |pot_type| pot_type.description)
                    }
                }
            }

            div {
                class: "inputs-section",
                {get_fields_for_type(&selected_type()).iter().map(|field| {
                    rsx! { InputGroup { field: field.clone(), values: input_values } }
                })}
            }

            // Seção de resultado
            div {
                class: "result-section",
                if let Some(vol) = volume() {
                    div {
                        class: "result-value",
                        style: "font-size: 1.5em; font-weight: bold; color: #4CAF50;",
                        "Volume: {(vol / 1000.0):.2} litros"
                    }
                    div {
                        class: "result-conversions",
                        style: "margin-top: 10px; color: #aaa;",
                        p { "≈ {vol:.2} cm³" }
                        p { "≈ {(vol / 1000000.0):.6} m³" }
                    }
                } else {
                    div {
                        class: "result-placeholder",
                        style: "color: #888;",
                        "Preencha todos os campos para calcular o volume"
                    }
                }
                small {
                    class: "calculation-note",
                    style: "display: block; margin-top: 10px; color: #666; font-size: 0.8em;",
                    "Nota: Os resultados são aproximados (≈) e baseados nas fórmulas geométricas padrão."
                }
            }
        }
        hr { }
    }
}
