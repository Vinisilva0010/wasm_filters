use wasm_bindgen::prelude::*;

// Essa macro #[wasm_bindgen] é o segredo.
// Ela diz: "Exporte essa função para que o JavaScript consiga enxergar ela".
#[wasm_bindgen]
pub fn greet(name: &str) -> String {
    return format!("Olá, {}! Esta mensagem veio do Rust ultra-rápido! 🦀", name);
}

// Aqui vamos preparar o terreno para processar imagem (lógica virá depois)
#[wasm_bindgen]
pub fn apply_grayscale(image_data: &mut [u8]) {
    // A imagem é apenas um monte de números (R, G, B, Alpha)
    // Vamos percorrer cada pixel e transformar em cinza
    // Cada pixel tem 4 valores: Vermelho, Verde, Azul, Transparência
    
    let mut i = 0;
    while i < image_data.len() {
        let r = image_data[i] as f32;
        let g = image_data[i + 1] as f32;
        let b = image_data[i + 2] as f32;
        
        // Fórmula matemática padrão para escala de cinza (Luminosidade)
        let gray = (0.299 * r + 0.587 * g + 0.114 * b) as u8;

        image_data[i] = gray;     // R
        image_data[i + 1] = gray; // G
        image_data[i + 2] = gray; // B
        // O i+3 é a transparência (Alpha), não mexemos nela

        i += 4; // Pula para o próximo pixel
    }
}

#[wasm_bindgen]
pub fn invert_colors(image_data: &mut [u8]) {
    let mut i = 0;
    while i < image_data.len() {
        // Inverter é subtrair o valor atual do valor máximo (255)
        image_data[i] = 255 - image_data[i];         // R
        image_data[i + 1] = 255 - image_data[i + 1]; // G
        image_data[i + 2] = 255 - image_data[i + 2]; // B
        // Não mexemos no Alpha (i + 3)
        
        i += 4;
    }
}