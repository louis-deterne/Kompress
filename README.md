# 🗜️ Kompress — CLI de compression en Rust

![Rust](https://img.shields.io/badge/Rust-1.95%2B-orange?style=flat-square&logo=rust)
![Version](https://img.shields.io/badge/version-1.0.0-blue?style=flat-square)
![License](https://img.shields.io/badge/license-MIT-green?style=flat-square)
![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS-lightgrey?style=flat-square)

Un outil en ligne de commande pour **compresser et décompresser** des fichiers au format `.gz`, écrit en Rust. Avec un splash screen coloré au lancement et une barre de progression en temps réel.

```
██   ██  ██████  ███    ███ ██████  ██████  ███████ ███████ ███████ 
██  ██  ██    ██ ████  ████ ██   ██ ██   ██ ██      ██      ██      
█████   ██    ██ ██ ████ ██ ██████  ██████  █████   ███████ ███████ 
██  ██  ██    ██ ██  ██  ██ ██      ██   ██ ██           ██      ██ 
██   ██  ██████  ██      ██ ██      ██   ██ ███████ ███████ ███████
                                                                    
  >>> CLI de compression de fichiers | v1.0 <<<
```

---

## Fonctionnalités

- Compression de fichiers en `.gz` avec niveau réglable (1 à 9)
- Décompression de fichiers `.gz`
- Affichage des infos d'un fichier compressé (taille, taux de gain)
- splash screen coloré au lancement
- Barre de progression en temps réel
- Compatible Windows, Linux et macOS

---

## Installation

### Prérequis

Installe Rust via [rustup.rs](https://rustup.rs/) :

- **Windows** : téléchargez et lancez `rustup-init.exe` sur le site
- **Linux/macOS** : `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`

### Compiler le projet

```bash
git clone https://github.com/louis-deterne/Kompress.git
cd Kompress
cargo build --release
```

Le binary est disponible dans `./target/release/compressor.exe` (Windows) ou `./target/release/compressor` (Linux/macOS).

---

## Utilisation

### Compresser un fichier

```bash
# Compression simple (crée fichier.txt.gz)
cargo run -- compress fichier.txt

# Avec un nom de sortie personnalisé
cargo run -- compress fichier.txt --output archive.gz

# Avec le niveau de compression maximum (9)
cargo run -- compress fichier.txt --level 9
```

### Décompresser un fichier

```bash
cargo run -- decompress fichier.txt.gz

# Avec un nom de sortie personnalisé
cargo run -- decompress fichier.txt.gz --output resultat.txt
```

### Voir les infos d'un fichier .gz

```bash
cargo run -- info fichier.txt.gz
```

**Exemple de sortie :**
```
Fichier            : fichier.txt.gz
Taille compressee  : 1.28 Ko
Taille originale   : 2.88 Ko
Taux de compression: 55.5%
```

---
## Dépendances

| Crate | Rôle |
|---|---|
| `clap` | Parsing des arguments CLI |
| `flate2` | Compression/décompression gzip |
| `crossterm` | Couleurs dans le terminal |


---
## Ce que j'ai appris avec ce projet

| Concept Rust | Où dans le code |
|---|---|
| `struct` et `enum` | Définition de `Cli` et `Commands` |
| `Result<T, E>` | Toutes les fonctions retournent `Result` |
| L'opérateur `?` | Propagation d'erreurs sans panique |
| `match` exhaustif | Dans `main()` et `format_size()` |
| `Option<T>` | Paramètre `output` optionnel |
| Références `&str` | Paramètres des fonctions |
| Crates externes | `clap`, `flate2`, `crossterm` |


---

## Idées d'améliorations futures

- [ ] Support du format `.zip` et `.tar.gz`
- [ ] Compression de dossiers entiers (récursif)
- [ ] Mode `--verbose` avec statistiques détaillées
- [ ] Chiffrement du fichier compressé avec mot de passe
- [ ] Benchmark automatique des niveaux de compression

---

## Licence

MIT — libre d'utilisation et de modification.
