use std::process::Command;
use std::io::{self, Write};
use std::fs;

fn main() -> io::Result<()> {
    let url = "https://archive.org/download/ElPrincipitoAntoineDeSaintExupery/El_principito-_Antoine_De_Saint_Exupery_djvu.txt";
    let nombre_archivo = "libro.txt";
    println!("[Sistema] Descargando libro...");

    let estatus = Command::new("curl")
        .arg("-L")
        .arg("-o")
        .arg(nombre_archivo)
        .arg(url)
        .status()
        .expect("Error al ejecutar curl");
    if !estatus.success() {
        println!("[Error] No se pudo descargar el archivo.");
        return Ok(());
    }
    let mut palabra_buscada = String::new();
    print!("Ingrese la palabra que desea buscar en el libro: ");
    io::stdout().flush()?;
    io::stdin().read_line(&mut palabra_buscada)?;
    let palabra_buscada = palabra_buscada.trim().to_lowercase();
    println!("[Procesando] Analizando el texto...");
    let contenido = fs::read_to_string(nombre_archivo)
        .expect("No se pudo leer el archivo descargado")
        .to_lowercase();
    let total = contenido.matches(&palabra_buscada).count();
    println!("\nLa palabra '{}' aparece {} veces.", palabra_buscada, total);

    Ok(())
}