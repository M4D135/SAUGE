//! Prototype local sur relevés fictifs. Sans connexion, journal ni appel au modèle.
use serde::Serialize;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Revision {
    session: u64,
    ticket: u64,
    glpi: u64,
    ad: u64,
    parc: u64,
}

struct Contexte<'a> {
    revision: Revision,
    accord: Option<Revision>,
    droits: [bool; 3],
    demandeurs: &'a [&'a str],
    annuaire: &'a [Compte<'a>],
    parc: &'a [Poste<'a>],
    mention: Option<&'a str>,
    affectation: &'a str,
}
struct Compte<'a> {
    login: &'a str,
    equipe: &'a str,
    actif: bool,
}
#[derive(Clone, Copy)]
struct Poste<'a> {
    id: u64,
    nom: &'a str,
    login: &'a str,
}
#[derive(Serialize, Debug, PartialEq)]
struct Candidat<'a> {
    id: u64,
    poste: &'a str,
    mention_dans_le_ticket: bool,
}
#[derive(Serialize, Debug, PartialEq)]
struct Comparaison<'a> {
    ticket: u64,
    groupe_de_traitement: &'a str,
    equipe_annuaire: &'a str,
    candidats: Vec<Candidat<'a>>,
    #[serde(skip)]
    revision: Revision,
}
#[derive(Debug, PartialEq)]
enum Refus {
    Autorisation,
    Demandeur,
    Annuaire,
    Releve,
    Choix,
}

fn qualifie(login: &str) -> bool {
    let valide = |s: &str| {
        !s.is_empty()
            && s.len() <= 128
            && s.bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"_.-".contains(&c))
            && s.bytes().any(|c| c.is_ascii_alphanumeric())
    };
    login
        .split_once('\\')
        .is_some_and(|(dom, u)| valide(dom) && valide(u))
}
fn comparer<'a>(c: &Contexte<'a>) -> Result<Comparaison<'a>, Refus> {
    if c.accord != Some(c.revision) || c.droits.contains(&false) {
        return Err(Refus::Autorisation);
    }
    let [login] = c.demandeurs else {
        return Err(Refus::Demandeur);
    };
    if !qualifie(login) {
        return Err(Refus::Demandeur);
    }
    let mut comptes = c
        .annuaire
        .iter()
        .filter(|a| a.login.eq_ignore_ascii_case(login));
    let compte = comptes.next().filter(|a| a.actif).ok_or(Refus::Annuaire)?;
    if comptes.next().is_some() {
        return Err(Refus::Annuaire);
    }
    let mut candidats = Vec::new();
    for p in c
        .parc
        .iter()
        .filter(|p| p.login.eq_ignore_ascii_case(login))
    {
        if p.id == 0 || p.nom.is_empty() || c.parc.iter().filter(|r| r.id == p.id).count() != 1 {
            return Err(Refus::Releve);
        }
        candidats.push(Candidat {
            id: p.id,
            poste: p.nom,
            mention_dans_le_ticket: c.mention.is_some_and(|n| n.eq_ignore_ascii_case(p.nom)),
        });
    }
    Ok(Comparaison {
        ticket: c.revision.ticket,
        groupe_de_traitement: c.affectation,
        equipe_annuaire: compte.equipe,
        candidats,
        revision: c.revision,
    })
}
// Revérifier la session et le relevé y compris lorsque le poste était le seul résultat.
fn verifier_choix(c: &Contexte, avant: &Comparaison, id: u64) -> Result<(), Refus> {
    let actuel = comparer(c)?;
    if &actuel != avant || !actuel.candidats.iter().any(|p| p.id == id) {
        return Err(Refus::Choix);
    }
    Ok(())
}
fn exemple() -> Contexte<'static> {
    let revision = Revision {
        session: 1,
        ticket: 42,
        glpi: 2,
        ad: 3,
        parc: 4,
    };
    Contexte {
        revision,
        accord: Some(revision),
        droits: [true; 3],
        demandeurs: &[r"LAB\cmartin"],
        affectation: "Support N2",
        mention: Some("PC-LAB-0007"),
        annuaire: &[
            Compte {
                login: r"LAB\cmartin",
                equipe: "Finances",
                actif: true,
            },
            Compte {
                login: r"EST\cmartin",
                equipe: "Achats",
                actif: true,
            },
        ],
        parc: &[
            Poste {
                id: 7,
                nom: "PC-LAB-0007",
                login: r"lab\CMartin",
            },
            Poste {
                id: 21,
                nom: "PC-LAB-0021",
                login: r"LAB\cmartin",
            },
            Poste {
                id: 42,
                nom: "PC-LAB-0042",
                login: r"EST\cmartin",
            },
        ],
    }
}
pub fn demo(id: Option<u64>) -> Result<String, Box<dyn std::error::Error>> {
    let c = exemple();
    let r = comparer(&c).map_err(|_| "Correspondance refusée")?;
    if let Some(id) = id {
        verifier_choix(&c, &r, id).map_err(|_| "Poste hors sélection")?;
    }
    Ok(serde_json::to_string_pretty(
        &serde_json::json!({"simulation":r,"choix_verifie":id,"execution":false}),
    )?)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn homonyme_et_indices() {
        let mut c = exemple();
        let r = comparer(&c).unwrap();
        assert_eq!(r.candidats.len(), 2);
        assert!(r.candidats[0].mention_dans_le_ticket);
        assert_ne!(r.equipe_annuaire, r.groupe_de_traitement);
        assert_eq!(verifier_choix(&c, &r, 7), Ok(()));
        assert_eq!(verifier_choix(&c, &r, 42), Err(Refus::Choix));
        c.mention = Some("PC-LAB-0042");
        assert!(
            !comparer(&c)
                .unwrap()
                .candidats
                .iter()
                .any(|p| p.mention_dans_le_ticket)
        );
    }
    #[test]
    fn nom_insuffisant() {
        for login in [
            "Camille Martin",
            "cmartin",
            "",
            r"\user",
            r"LAB\user\extra",
            r"lab\ ",
            r"lab\..",
        ] {
            assert!(!qualifie(login))
        }
        let mut c = exemple();
        c.demandeurs = &[r"LAB\cmartin", r"EST\cmartin"];
        assert_eq!(comparer(&c), Err(Refus::Demandeur));
        c.demandeurs = &[];
        assert_eq!(comparer(&c), Err(Refus::Demandeur));
    }
    #[test]
    fn refus_si_compte_inactif_ou_ambigu() {
        let mut c = exemple();
        c.annuaire = &[Compte {
            login: r"LAB\cmartin",
            actif: false,
            equipe: "X",
        }];
        assert_eq!(comparer(&c), Err(Refus::Annuaire));
        c.annuaire = &[
            Compte {
                login: r"LAB\cmartin",
                actif: true,
                equipe: "X",
            },
            Compte {
                login: r"LAB\cmartin",
                actif: true,
                equipe: "Y",
            },
        ];
        assert_eq!(comparer(&c), Err(Refus::Annuaire));
    }
    #[test]
    fn aucun_choix_implicite() {
        let mut c = exemple();
        let doublon = [c.parc[0]; 2];
        c.parc = &doublon;
        assert_eq!(comparer(&c), Err(Refus::Releve));
        c.parc = &[];
        let r = comparer(&c).unwrap();
        assert_eq!(verifier_choix(&c, &r, 7), Err(Refus::Choix));
        let json = demo(None).unwrap();
        assert!(!json.contains("cmartin"));
        assert!(json.contains("\"choix_verifie\": null"));
    }
    #[test]
    fn consentement_et_retrait() {
        let mut c = exemple();
        let r = comparer(&c).unwrap();
        for i in 0..3 {
            c.droits[i] = false;
            assert_eq!(verifier_choix(&c, &r, 7), Err(Refus::Autorisation));
            c.droits[i] = true;
        }
        c.accord = None;
        assert_eq!(comparer(&c), Err(Refus::Autorisation));
        c.accord = Some(c.revision);
        c.revision.parc += 1;
        assert_eq!(verifier_choix(&c, &r, 7), Err(Refus::Autorisation));
        c.accord = Some(c.revision);
        assert_eq!(verifier_choix(&c, &r, 7), Err(Refus::Choix));
    }
}
