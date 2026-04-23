use clap::{Parser, Subcommand};
use crossterm::{
    execute,
    style::{Color, Print, ResetColor, SetForegroundColor},
};
use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write, stdout};
use std::path::Path;
use std::time::Instant;

// =============================================
//  ARGUMENTS CLI
// =============================================

#[derive(Parser)]
#[command(name = "compressor", about = "Outil CLI de compression", version = "1.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Compresse un fichier en .gz
    Compress {
        input: String,
        #[arg(short, long)]
        output: Option<String>,
        #[arg(short, long, default_value = "6")]
        level: u32,
    },
    /// Décompresse un fichier .gz
    Decompress {
        input: String,
        #[arg(short, long)]
        output: Option<String>,
    },
    /// Affiche les infos d'un fichier .gz
    Info {
        input: String,
    },
}

// =============================================
//  MAIN
// =============================================

fn main() -> Result<(), io::Error> {
    show_splash()?;

    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Compress { input, output, level } => {
            compress_file(&input, output.as_deref(), level)
        }
        Commands::Decompress { input, output } => {
            decompress_file(&input, output.as_deref())
        }
        Commands::Info { input } => {
            show_info(&input)
        }
    };

    if let Err(e) = result {
        eprintln!("Erreur : {}", e);
        std::process::exit(1);
    }

    Ok(())
}

// =============================================
//  SPLASH SCREEN
// =============================================

fn show_splash() -> Result<(), io::Error> {
    let mut out = stdout();

    execute!(out, SetForegroundColor(Color::Blue))?;
    execute!(out, Print("██   ██  ██████  ███    ███ ██████  ██████  ███████ ███████ ███████\n"))?;
    execute!(out, SetForegroundColor(Color::Blue))?;
    execute!(out, Print("██  ██  ██    ██ ████  ████ ██   ██ ██   ██ ██      ██      ██     \n"))?;
    execute!(out, SetForegroundColor(Color::Blue))?;
    execute!(out, Print("█████   ██    ██ ██ ████ ██ ██████  ██████  █████   ███████ ███████\n"))?;
    execute!(out, SetForegroundColor(Color::Blue))?;
    execute!(out, Print("██  ██  ██    ██ ██  ██  ██ ██      ██   ██ ██           ██      ██\n"))?;
    execute!(out, SetForegroundColor(Color::Blue))?;
    execute!(out, Print("██   ██  ██████  ██      ██ ██      ██   ██ ███████ ███████ ███████\n"))?;
    execute!(out, SetForegroundColor(Color::Green))?;
    execute!(out, Print("\n  >>> CLI de compression de fichiers | v1.0 <<<\n\n"))?;
    execute!(out, ResetColor)?;

    Ok(())
}

// =============================================
//  COMPRESSION
// =============================================

fn compress_file(input: &str, output: Option<&str>, level: u32) -> Result<(), io::Error> {
    let input_path = Path::new(input);
    if !input_path.exists() {
        return Err(io::Error::new(io::ErrorKind::NotFound, format!("Fichier introuvable : {}", input)));
    }

    let output_path = output.map(String::from).unwrap_or_else(|| format!("{}.gz", input));
    let level = level.clamp(1, 9);
    let file_size = std::fs::metadata(input)?.len();

    println!("Compression : {} -> {}", input, output_path);
    println!("Niveau : {}/9  |  Taille source : {}", level, format_size(file_size));

    let input_file = File::open(input)?;
    let output_file = File::create(&output_path)?;
    let mut reader = BufReader::new(input_file);
    let mut writer = GzEncoder::new(BufWriter::new(output_file), Compression::new(level));

    let start = Instant::now();
    let mut buffer = vec![0u8; 8192];
    let mut done = 0u64;

    loop {
        let n = reader.read(&mut buffer)?;
        if n == 0 { break; }
        writer.write_all(&buffer[..n])?;
        done += n as u64;
        let pct = (done * 100 / file_size.max(1)) as u32;
        print!("\r  Progression : {}%   ", pct);
        let _ = io::stdout().flush();
    }

    writer.finish()?;
    println!();

    let out_size = std::fs::metadata(&output_path)?.len();
    let ratio = (1.0 - out_size as f64 / file_size as f64) * 100.0;
    println!("Termine en {:.2}s  |  {} (gain : {:.1}%)\n", start.elapsed().as_secs_f64(), format_size(out_size), ratio);

    Ok(())
}

// =============================================
//  DECOMPRESSION
// =============================================

fn decompress_file(input: &str, output: Option<&str>) -> Result<(), io::Error> {
    let input_path = Path::new(input);
    if !input_path.exists() {
        return Err(io::Error::new(io::ErrorKind::NotFound, format!("Fichier introuvable : {}", input)));
    }

    let output_path = output.map(String::from).unwrap_or_else(|| {
        input.strip_suffix(".gz").unwrap_or(input).to_string() + ".decompressed"
    });

    println!("Decompression : {} -> {}", input, output_path);

    let input_file = File::open(input)?;
    let output_file = File::create(&output_path)?;
    let mut decoder = GzDecoder::new(BufReader::new(input_file));
    let mut writer = BufWriter::new(output_file);

    let start = Instant::now();
    let mut buffer = vec![0u8; 8192];
    let mut total = 0u64;

    loop {
        let n = decoder.read(&mut buffer)?;
        if n == 0 { break; }
        writer.write_all(&buffer[..n])?;
        total += n as u64;
    }

    writer.flush()?;
    println!("Termine en {:.2}s  |  {}\n", start.elapsed().as_secs_f64(), format_size(total));

    Ok(())
}

// =============================================
//  INFO
// =============================================

fn show_info(input: &str) -> Result<(), io::Error> {
    let input_path = Path::new(input);
    if !input_path.exists() {
        return Err(io::Error::new(io::ErrorKind::NotFound, format!("Fichier introuvable : {}", input)));
    }

    let compressed_size = std::fs::metadata(input)?.len();
    let file = File::open(input)?;
    let mut decoder = GzDecoder::new(BufReader::new(file));
    let mut buf = Vec::new();
    decoder.read_to_end(&mut buf)?;
    let original_size = buf.len() as u64;
    let ratio = (1.0 - compressed_size as f64 / original_size as f64) * 100.0;

    println!("Fichier            : {}", input);
    println!("Taille compressee  : {}", format_size(compressed_size));
    println!("Taille originale   : {}", format_size(original_size));
    println!("Taux de compression: {:.1}%\n", ratio);

    Ok(())
}

// =============================================
//  UTILITAIRES
// =============================================

fn format_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;
    match bytes {
        b if b >= GB => format!("{:.2} Go", b as f64 / GB as f64),
        b if b >= MB => format!("{:.2} Mo", b as f64 / MB as f64),
        b if b >= KB => format!("{:.2} Ko", b as f64 / KB as f64),
        b => format!("{} octets", b),
    }
}