//! Reads `copy-lot.ini`: one source directory per aircraft model.

use std::io::ErrorKind;
use std::path::PathBuf;

pub const NOM_FICHIER: &str = "copy-lot.ini";

pub struct Source {
    pub modele: String,
    pub repertoire: PathBuf,
}

/// Reads `copy-lot.ini`, located next to the executable.
pub fn charger() -> Result<Vec<Source>, String> {
    let chemin = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .with_file_name(NOM_FICHIER);
    let texte = std::fs::read_to_string(&chemin).map_err(|e| match e.kind() {
        ErrorKind::InvalidData => format!(
            "{} doit être enregistré en UTF-8.",
            chemin.display()
        ),
        _ => format!("Impossible de lire {} : {}", chemin.display(), e),
    })?;
    analyser(&texte).map_err(|e| format!("{} : {}", chemin.display(), e))
}

/// Parses the file content: `Model = directory` lines of the `[sources]` section,
/// `;` or `#` comments. The line order is kept.
pub fn analyser(texte: &str) -> Result<Vec<Source>, String> {
    let mut sources: Vec<Source> = Vec::new();
    let mut dans_sources = false;
    for (index, ligne) in texte.trim_start_matches('\u{feff}').lines().enumerate() {
        let numero = index + 1;
        let ligne = ligne.trim();
        if ligne.is_empty() || ligne.starts_with(';') || ligne.starts_with('#') {
            continue;
        }
        if let Some(section) = ligne.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            dans_sources = section.trim().eq_ignore_ascii_case("sources");
            continue;
        }
        if !dans_sources {
            continue;
        }
        let Some((modele, repertoire)) = ligne.split_once('=') else {
            return Err(format!(
                "ligne {numero} : « {ligne} » n'est pas de la forme Modèle = chemin"
            ));
        };
        let (modele, repertoire) = (modele.trim(), repertoire.trim());
        if modele.is_empty() || repertoire.is_empty() {
            return Err(format!("ligne {numero} : modèle ou chemin vide"));
        }
        if sources.iter().any(|s| s.modele == modele) {
            return Err(format!(
                "ligne {numero} : le modèle « {modele} » apparaît deux fois"
            ));
        }
        sources.push(Source {
            modele: modele.to_string(),
            repertoire: PathBuf::from(repertoire),
        });
    }
    if sources.is_empty() {
        return Err("aucune source dans la section [sources]".to_string());
    }
    Ok(sources)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lit_les_sources_dans_l_ordre() {
        let texte = "\u{feff}; commentaire\n[autre]\nX = ignore\n[sources]\n\
                     H160 = \\\\nas\\doc\\Ansible\r\n# autre commentaire\n\
                     Super Puma = C:\\Sources\\SP\n";
        let sources = analyser(texte).unwrap();
        let modeles: Vec<&str> = sources.iter().map(|s| s.modele.as_str()).collect();
        assert_eq!(modeles, ["H160", "Super Puma"]);
        assert_eq!(sources[0].repertoire, PathBuf::from("\\\\nas\\doc\\Ansible"));
    }

    #[test]
    fn refuse_les_fichiers_invalides() {
        assert!(analyser("").is_err());
        assert!(analyser("[sources]\nH160\n").is_err());
        assert!(analyser("[sources]\nH160 =\n").is_err());
        assert!(analyser("[sources]\nH160 = a\nH160 = b\n").is_err());
        assert!(analyser("H160 = hors section\n").is_err());
    }

    #[test]
    fn l_exemple_est_valide() {
        let sources = analyser(include_str!("../copy-lot.ini.example")).unwrap();
        let modeles: Vec<&str> = sources.iter().map(|s| s.modele.as_str()).collect();
        assert_eq!(modeles, ["H160", "H140", "H175", "Super Puma"]);
    }
}
