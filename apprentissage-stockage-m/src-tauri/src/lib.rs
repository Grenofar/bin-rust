use std::collections::HashMap;
use std::fs;
// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            stockagetemp,
            chargercarnet,
            ajout,
            guitemp
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[tauri::command]
fn stockagetemp() {
    let texte = fs::read_to_string("carnet.json").unwrap_or_default();
    let mut carnet: HashMap<String, String> = serde_json::from_str(&texte).unwrap_or_default();
    carnet.insert("ville".to_string(), "Paris".to_string());
    println!("{}", carnet["ville"]);
    carnet.insert("ville".to_string(), "Lyon".to_string());
    //println!("{}", carnet["ville"]);
    //carnet.remove("ville");
    fs::write("carnet.json", serde_json::to_string(&carnet).unwrap()).unwrap();
}

#[tauri::command]
fn chargercarnet() -> String {
    let texte = fs::read_to_string("carnet.json").unwrap_or_default();
    let mut carnet: HashMap<String, String> = serde_json::from_str(&texte).unwrap_or_default();
    let mut html = String::new();
    for (nom, valeur) in carnet.iter() {
        html = html + &format!("<h1>{nom}: {valeur}</h1>");
    }
    println!("Fonction executé");
    html
}
#[tauri::command]
fn ajout(table: String, valeur: String) {
    let texte = fs::read_to_string("carnet.json").unwrap_or_default();
    let mut carnet: HashMap<String, String> = serde_json::from_str(&texte).unwrap_or_default();
    carnet.insert(table, valeur);
    fs::write("carnet.json", serde_json::to_string(&carnet).unwrap()).unwrap();
}
#[tauri::command]
fn guitemp() -> String {
    let texte = fs::read_to_string("carnet.json").unwrap_or_default();
    let mut carnet: HashMap<String, String> = serde_json::from_str(&texte).unwrap_or_default();
    let mut html = String::new();
    for (nom, valeur) in carnet.iter() {
        html = html + &format!("<h1>{nom}: {valeur}</h1>");
    }
    println!("Fonction executé");
    html
}
