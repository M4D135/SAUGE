//! Rendu HTML autonome. Les liens ne quittent jamais le document.
use std::{fmt::Write as _, path::Path};
type Vue<'a> = [&'a str; 12];
type Entree<'a> = [&'a str; 8];
fn e(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn i(name: &str) -> String {
    format!(r##"<svg aria-hidden="true"><use href="#i-{name}"/></svg>"##)
}
fn a(dest: &str, ic: &str, title: &str, class: &str) -> String {
    format!(
        r##"<a class="{class}" href="#{dest}">{}{title}</a>"##,
        i(ic)
    )
}
fn bouton(dest: &str, ic: &str, title: &str) -> String {
    format!(
        r##"<a class="carre" href="#{dest}" title="{title}" aria-label="{title}">{}</a>"##,
        i(ic)
    )
}
fn sprite() -> String {
    let mut svg = String::from("<svg class=sprite aria-hidden=true><defs>");
    for line in include_str!("icones.txt").lines() {
        let (name, path) = line.split_once(' ').unwrap();
        write!(
            svg,
            r#"<symbol id="i-{name}" viewBox="0 0 24 24"><path d="{path}"/></symbol>"#
        )
        .unwrap();
    }
    svg + "</defs></svg>"
}
fn groupes(vues: &[Vue], id: &str, all: bool) -> String {
    let mut s = String::new();
    let mut previous = "";
    let mut items: Vec<_> = vues.iter().collect();
    if all {
        let mut sections = Vec::new();
        for v in vues {
            if !sections.contains(&v[2]) {
                sections.push(v[2])
            }
        }
        items.sort_by_key(|v| sections.iter().position(|g| *g == v[2]));
    } else {
        let ordre = [
            "accueil",
            "tickets",
            "planning",
            "pilotage",
            "Postes",
            "deploiement",
            "Annuaire",
            "Applications",
            "discussion",
            "identite",
            "equipes",
            "journal",
            "fenetres",
            "reglages",
        ];
        items = ordre
            .iter()
            .filter_map(|key| vues.iter().find(|r| r[0] == *key))
            .collect();
    }
    for v in items {
        let section = if all {
            v[2]
        } else {
            match v[0] {
                "identite" | "equipes" | "discussion" => "Relations et IA",
                "journal" | "fenetres" | "reglages" => "Bureau",
                _ => match v[1] {
                    "WAPTEXT" => "Parc et annuaire",
                    _ => "Assistance",
                },
            }
        };
        if previous != section {
            if !previous.is_empty() {
                s.push_str("</div>")
            }
            write!(s, "<div class=groupe><h4>{section}{}</h4>", i("down")).unwrap();
            previous = section;
        }
        let count = match v[0] {
            "tickets" => "2 844",
            "Postes" => "2 844",
            "planning" => "3",
            "discussion" => "1",
            _ => "",
        };
        let title = if all {
            v[3]
        } else {
            match v[0] {
                "pilotage" => "Supervision",
                "Annuaire" => "Active Directory",
                "Applications" => "Logiciels",
                "Postes" => "Postes",
                "discussion" => "Assistant IA",
                "identite" => "Correspondances",
                "equipes" => "Équipes",
                "reglages" => "Réglages",
                "fenetres" => "Fenêtres",
                "journal" => "Journal",
                _ => v[3],
            }
        };
        let c = if v[0] == id { "nav actif" } else { "nav" };
        write!(
            s,
            r##"<a class="{c}" href="#{}"><span>{}</span>{title}<small>{}</small></a>"##,
            v[0],
            i(v[4]),
            if all { "" } else { count }
        )
        .unwrap()
    }
    s + "</div>"
}
fn cadre(v: &Vue, vues: &[Vue], pos: usize, total: usize) -> String {
    let id = v[0];
    let mut s = String::new();
    let prev = if pos == 0 { vues.len() - 1 } else { pos - 1 };
    let next = (pos + 1) % vues.len();
    write!(s,r##"<article id="{id}"><aside>
 <a href="#repertoire" class=logo><svg viewBox="0 0 40 40"><path fill="currentColor" d="M7 25C3 8 25 10 32 5Q35 31 16 31L26 16Q21 23 12 27L8 35 5 34 10 25Z"/></svg><strong>SAUGE<small>Bureau de support</small></strong></a>
 <div class=arbre><h4>{} Périmètre actif</h4>
 <a href="#referentiel" class=site>{} Tous les sites <small>3</small></a>
 <a href="#Lieux">{} Centre <small>948</small></a><a href="#Terrain">{} Est <small>948</small></a><a href="#Terrain">{} Nord <small>948</small></a>
 <a href="#equipes" class=site>{} Support N2 <small>28</small></a>
 </div><nav>{}</nav>{}</aside>
 <header><a href="#repertoire" class=search>{} Explorer le bureau <kbd>Vues</kbd></a>
 <a href="#identite" class=current>{} <b>#42</b><span>PC-LAB-0007</span></a>
 <a href="#panier" class=lot>{} Lot <strong>3</strong></a><em></em>
 <a class=ok href="#liens"><u></u> Maquette locale</a>
 {}<label for="nuit" class="btn mode">{} Thème</label>
 <a class=profile href="#connexion"><b class=avatar>LP</b><span>Technicienne<strong>Léa Petit</strong></span>{}</a></header>
 <main><div class=menus>{}<em></em>{}{}</div><div class=tabs>"##,
 i("down"),i("folder"),i("pin"),i("pin"),i("pin"),i("users"),groupes(vues,id,false),a("repertoire","grid","Toutes les vues","btn toutes"),
 i("search"),i("pc"),i("list"),a("droits","shield","Lecture seule","btn"),i("moon"),i("down"),
 [("accueil","Assistance"),("Parc","Parc"),("Depot","Paquets"),("Annuaire","Annuaire"),("discussion","Relais IA"),("personnaliser","Affichage"),("Console","Outils")].map(|(d,t)|format!(r##"<a href="#{d}">{t}</a>"##)).join(""),
 a("fenetres","sidebar","Répartir",""),bouton("personnaliser","settings","Personnaliser")).unwrap();
    let mut onglets = vec![
        "tickets",
        "Postes",
        "Annuaire",
        "identite",
        "discussion",
        "planning",
        "journal",
    ];
    if !onglets.contains(&id) {
        onglets.insert(0, id)
    }
    for key in onglets {
        let w = vues.iter().find(|r| r[0] == key).unwrap();
        let active = key == id;
        let label = match key {
            "Postes" => "Inventaire",
            "Annuaire" => "Explorateur AD",
            "identite" => "Correspondances",
            "discussion" => "Assistant IA",
            _ => w[3],
        };
        write!(
            s,
            r##"<a href="#{key}" class="{}">{}{label}{}</a>"##,
            if active { "actif" } else { "" },
            i(w[4]),
            i(if key == "tickets" { "star" } else { "down" })
        )
        .unwrap();
    }
    write!(
        s,
        r#"{}</div><div class=chemin>{}{}<span>{}</span>{}<b>{}</b><em></em>
 {}{}<span class=index>{:02} / {:02}</span>{}</div>"#,
        bouton("repertoire", "plus", "Ouvrir une vue"),
        bouton("repertoire", "sidebar", "Toutes les vues"),
        bouton(vues[prev][0], "left", "Vue précédente"),
        v[2],
        i("right"),
        v[3],
        if total > 0 {
            a("catalogue", "list", "Registre", "outil")
        } else {
            String::new()
        },
        a("repertoire", "grid", "Toutes les vues", "btn"),
        pos + 1,
        vues.len(),
        bouton(vues[next][0], "right", "Vue suivante")
    )
    .unwrap();
    s
}
fn pied(v: &Vue, nb: usize) -> String {
    format!(
        r##"</main><div class=info>{} <b>Maquette</b> · Données fictives · Aucune opération envoyée<em></em>{}<a href="#fenetres">{} Bureau</a></div>
 <footer>{} <strong>{}</strong> <span>Relevé de démonstration</span> {} 10 h 17 <em></em> {} {}</footer></article>"##,
        i("check"),
        if nb > 0 {
            a(
                "catalogue",
                "list",
                &format!("{nb} entrées au registre"),
                "",
            )
        } else {
            String::new()
        },
        i("sidebar"),
        i("data"),
        v[1],
        i("clock"),
        a("journal", "clock", "Journal", ""),
        a("alertes", "bell", "Rappels · 3", "")
    )
}
fn volet(titre: &str, ic: &str, couleur: &str, body: String) -> String {
    format!(
        r#"<section class="{couleur}"><h3>{}{titre}<em></em>{}{}</h3><div class=contenu>{body}</div></section>"#,
        i(ic),
        bouton("fenetres", "external", "Détacher · voir les fenêtres"),
        bouton("fenetres", "copy", "Réunir · voir les dispositions")
    )
}
fn badge(s: &str) -> String {
    let c = match s {
        "En cours" | "Simulé" | "Nouveau" | "Simulée" | "Sur accord" | "Planifiée" => "bleu",
        "Haute" | "Bloqué" | "Bloquée" | "Refusé" | "Exclue" | "Refusée" | "Conflit" => "rouge",
        "Hors ligne" | "En attente" | "À vérifier" | "À choisir" | "À confirmer" | "À relire"
        | "À renouveler" | "En pause" => "ambre",
        "Joignable" | "Conforme" | "Active" | "Actif" | "Vérifiée" | "Confirmé" | "Terminée"
        | "À jour" | "Unique" | "Lié" | "Disponible" | "Validé" | "Prêt" | "Accordée"
        | "Vérifié" => "vert",
        _ => return e(s),
    };
    format!("<span class='badge {c}'>{}</span>", e(s))
}
fn grille(v: &Vue) -> String {
    let tickets = v[0] == "tickets";
    let parc = v[0] == "Postes";
    let big = tickets || parc;
    let mut rows: Vec<_> = v[6..9].iter().map(|r| r.to_string()).collect();
    if tickets {
        for (j, (nom, grp)) in [
            ("Point d’accès à remplacer", "Réseau"),
            ("Borne Wi-Fi intermittente", "Réseau"),
            ("Dossier partagé inaccessible", "Support N2"),
            ("Installation du lecteur PDF", "Parc"),
            ("Écran noir au démarrage", "Support N2"),
            ("Téléphone sans tonalité", "Téléphonie"),
            ("Synchronisation du calendrier", "Support N1"),
            ("Ajout d’une boîte partagée", "Support N2"),
            ("Prêt de vidéoprojecteur", "Parc"),
            ("Salle de réunion hors ligne", "Réseau"),
            ("File d’attente saturée", "Support N2"),
            ("Raccourci métier absent", "Support N1"),
            ("Accès au site documentaire", "Support N1"),
            ("Micro du portable muet", "Parc"),
            ("Lecteur de carte non détecté", "Support N2"),
            ("Mise à jour de la console", "Parc"),
            ("Nouveau clavier", "Parc"),
            ("Accès à distance", "Réseau"),
        ]
        .iter()
        .enumerate()
        {
            rows.push(format!(
                "#{} · {nom} · {} · {} · {grp}",
                39 - j,
                ["En cours", "Nouveau", "En attente", "En cours", "En cours"][j % 5],
                ["Normale", "Haute", "Basse", "Normale"][j % 4]
            ));
        }
    }
    if parc {
        for j in 0..18 {
            rows.push(format!(
                "PC-LAB-{:04} · {} · 2.6.1 · {} · Il y a {} min",
                47 + j * 6,
                ["Centre", "Est", "Nord"][j % 3],
                if j % 6 == 2 {
                    "Hors ligne"
                } else {
                    "Joignable"
                },
                10 + j * 3
            ));
        }
    }
    let mut s = format!(
        "<div class=barre><span>{} {} <i> / </i> {} </span><em></em>{}{}</div>",
        i("clock"),
        v[1],
        "10 h 17",
        a("personnaliser", "settings", "Colonnes", "btn"),
        a(v[10], "arrow", v[11], "btn primaire")
    );
    if big {
        write!(s,r#"<div class=barre>{}{}{}{}</div><div class=barre><div class=champ>{} {}</div><div class=champ>Tous les sites {}</div>{}</div><div class=barre>{} <em></em>{}</div>"#,
 a(v[0],"list",if tickets{"Tous les tickets"}else{"Tous les postes"},"btn soft"),
 a(if tickets{"equipes"}else{"Analyse"},"chart",if tickets{"Équipes"}else{"Analyses"},"btn"),
 a(if tickets{"tournees"}else{"Terrain"},"pin","Carte","btn"),
 a(if tickets{"agenda"}else{"Lots"},"calendar",if tickets{"Calendrier"}else{"Lots et vagues"},"btn"),
 i("search"),if tickets{"ID, titre, demandeur ou machine"}else{"Nom, IP, utilisateur ou site"},i("down"),a(if tickets{"requetesGLPI"}else{"Requetes"},"filter","Filtres","btn"),
 if tickets{"<strong>2 844</strong> tickets · 28 attribués au support N2"}else{"<strong>2 844</strong> postes · 3 sites"},a(if tickets{"panier"}else{"Lots"},"list","Sélection · 3","outil")).unwrap();
    }
    s.push_str("<div class=table><table><thead><tr>");
    if big {
        s.push_str("<th><b class=case>−</b></th>")
    }
    for (k, name) in v[5].split(" · ").enumerate() {
        write!(
            s,
            "<th>{name} {}</th>",
            if k == 0 { "↑".into() } else { i("filter") }
        )
        .unwrap()
    }
    s.push_str("</tr></thead><tbody>");
    for (j, row) in rows.iter().enumerate() {
        write!(s, "<tr class='{}'>", if j == 0 { "sel" } else { "" }).unwrap();
        if big {
            write!(
                s,
                "<td><b class='case {}'>{}</b></td>",
                if j < 3 { "coche" } else { "" },
                if j < 3 { "✓" } else { "" }
            )
            .unwrap()
        }
        for (k, cell) in row.split(" · ").enumerate() {
            let value = if k == 0 && j == 0 {
                format!(r##"<a href="#{}">{}</a>"##, v[10], e(cell))
            } else {
                badge(cell)
            };
            write!(s, "<td>{value}</td>").unwrap()
        }
        s.push_str("</tr>")
    }
    s.push_str("</tbody></table></div>");
    if !big {
        s.push_str(&bas(v));
        s.push_str(&suites(v));
    }
    s
}
fn bas(v: &Vue) -> String {
    let mut s = String::new();
    match v[0]{
 "identite"|"Annuaire"|"equipes"|"liens"=>{
 s.push_str("<h2>Parcours du ticket 42</h2><div class=chaine>");
 for (d,ic,b,t,etat) in [("tickets","ticket","GLPI · Demande 42","Impression bloquée au 2ᵉ étage","Demandeur unique"),("Annuaire","user","Active Directory · Camille Martin","LAB\\cmartin · Finances · Centre","Compte vérifié"),("Postes","pc","WAPT · Deux postes","PC-LAB-0007 et PC-LAB-0021","Choix requis")]{
 write!(s,r##"<a href="#{d}"><b class=avatar>{}</b><div><strong>{b}</strong>{t}</div><em></em><small>{etat}</small>{}</a>"##,i(ic),i("right")).unwrap();
 }s.push_str("</div>");
 }
 "fenetres"|"personnaliser"=>{
 s.push_str("<h2>Disposition enregistrée · Trio</h2><div class=moniteurs>");
 for (n,items) in [["Accueil","Interventions","Données"],["Tickets","Supervision","Réglages"]].iter().enumerate(){
 write!(s,"<div><div class=ecran><strong>{}</strong><strong>{}</strong><strong>{}</strong></div><b>Écran {} · {}</b></div>",items[0],items[1],items[2],n+1,if n==0{"150 %"}else{"100 %"}).unwrap()
 }s.push_str("</div><div class=barre><kbd>Alt + D</kbd> Détacher <kbd>Alt + R</kbd> Réunir <kbd>Alt + Z</kbd> Annuler</div>")
 }
 "Console"|"commandes"|"plans"=>{
 s.push_str("<h2>Console · scénario de lecture</h2><pre><b>GLPI</b>     tickets.open        id = 42\n         Vue du ticket ouverte dans la simulation\n<b>GLPI</b>     tickets.requester   id = 42\n         Accord local requis avant le rapprochement\n<b>WAPT</b>     inventory.by_user   user = [compte autorisé]\n         2 résultats · attendre le choix du technicien\n<b>WAPT</b>     inventory.open      id = [choix]\n         En attente · aucune commande exécutée</pre>")
 }
 "Parc"|"Supervision"|"pilotage"|"Analyse"|"rapports"|"accueil"|"Ping"=>{
 let (title,vals)=match v[0]{"Parc"|"Supervision"=>("Postes à vérifier par site",[("Centre",37),("Est",99),("Nord",59)]),"pilotage"=>("Demandes par équipe",[("Support N2",28),("Infrastructure",12),("Proximité",19)]),"Analyse"=>("Écarts par site",[("Centre",12),("Nord",9),("Est",5)]),"Ping"=>("Temps de réponse · ms",[("10 h 15",12),("10 h 16",16),("10 h 17",10)]),_=>("Demandes par file",[("Support",28),("Accès et postes",16),("Accès distant",9)])};
 write!(s,"<h2>{title}</h2><div class=barplot>").unwrap();
 for (l,x) in vals{write!(s,"<div><b>{l}</b><span><u style='width:{}%'></u></span><strong>{x}</strong></div>",x*100/vals.iter().map(|x|x.1).max().unwrap()).unwrap()}s.push_str("</div>");
 }
 _=>{
 write!(s,"<h2>{} · détail de la sélection</h2><div class=champs>",v[3]).unwrap();
 for (k,val) in v[5].split(" · ").zip(v[6].split(" · ")){write!(s,"<div><small>{k}</small><strong>{}</strong></div>",badge(val)).unwrap()}
 write!(s,"<div><small>Origine</small><strong>{}</strong></div></div>",v[1]).unwrap();
 }}
    s
}
fn discussion() -> String {
    format!(
        r##"<div class=barre>{}{}<em></em><small>Fil de démonstration</small></div>
 <div class=chat><div class=moi>Montre-moi le ticket 42 puis ouvre la fiche WAPT de la machine du demandeur.</div>
 <h2>{} Relais <small>10 h 17</small></h2>
 <p>La demande concerne une impression bloquée au deuxième étage. Deux postes correspondent au compte du demandeur.</p>
 <div class=choix><a href="#Accueil">{} <span><b>PC-LAB-0007</b>Centre · cité dans le ticket</span><em></em><strong>Joignable</strong>{}</a>
 <a href="#Postes">{} <span><b>PC-LAB-0021</b>Est · dernière activité hier</span><em></em>Hors ligne {}</a></div>
 <p>Quel poste veux-tu examiner ? Je n’ouvre aucune fiche sans ton choix.</p>{}
 <div class=moi>Compare leurs dernières observations avant de choisir.</div>
 <p>Le poste du Centre a communiqué à 10 h 17. Celui de l’Est n’a pas donné de nouvelles depuis hier. La mention dans le ticket est un indice, pas une preuve d’affectation.</p></div>
 <div class=champ>{} Réponse simulée · envoi désactivé<em></em>{}</div>"##,
        a("conversations", "chat", "Conversations", "btn"),
        a("liens", "link", "3 sources", "btn"),
        i("spark"),
        i("pc"),
        i("right"),
        i("pc"),
        i("right"),
        a(
            "identite",
            "link",
            "Vérifier les correspondances",
            "btn soft"
        ),
        i("edit"),
        i("arrow")
    )
}
fn fiche(v: &Vue) -> String {
    let sel = v[6].split(" · ").next().unwrap();
    let (hero, details, sub, rows) = match v[0] {
        "tickets" | "suivi" | "planning" | "discussion" | "brouillon" => (
            "Impression bloquée au 2ᵉ étage",
            "Depuis ce matin, les documents du poste PC-LAB-0007 restent dans la file de l’imprimante du couloir.",
            "#42 · Incident",
            vec![
                ("Demandeur", "Camille Martin"),
                ("Groupe attribué", "Support N2"),
                ("Site", "Centre · Atrium"),
                ("Technicienne", "Léa Petit"),
                ("Échéance", "Aujourd’hui à 14 h"),
            ],
        ),
        "Postes" | "Accueil" | "Inventaire" | "Ping" | "Reboot" | "Service" => (
            "PC-LAB-0007",
            "Portable 14″ · Windows 11 · Agent 2.6.1. Dernier inventaire reçu aujourd’hui à 10 h 17.",
            "WAPT · Centre",
            vec![
                ("Dernier compte", "LAB\\cmartin"),
                ("Adresse IP", "192.0.2.7"),
                ("Unité", "Portables"),
                ("État", "Joignable"),
                ("Ticket associé", "#42 · À confirmer"),
            ],
        ),
        "identite" | "Annuaire" | "equipes" => (
            "Camille Martin",
            "Un homonyme du site Est est écarté. La vérification repose sur le compte qualifié et le périmètre autorisé.",
            "AD · Centre",
            vec![
                ("Compte", "LAB\\cmartin"),
                ("Équipe AD", "Finances"),
                ("Traitement GLPI", "Support N2"),
                ("Postes WAPT", "2 correspondances"),
                ("Affectation", "À confirmer"),
            ],
        ),
        _ => (
            sel,
            v[9],
            v[1],
            v[5].split(" · ").zip(v[6].split(" · ")).collect(),
        ),
    };
    let mut s = format!(
        r##"<div class=double><div class="carte nuance"><div class=tags><b>{sub}</b>{}</div><h1>{hero}</h1><p>{details}</p><div class=barre>{}{}</div></div><div class=carte><h2>{} {}</h2>"##,
        if sub.starts_with('#') {
            badge("En cours") + &badge("Haute")
        } else {
            badge("Simulé")
        },
        a(v[10], "arrow", v[11], "btn primaire"),
        if v[0] == "tickets" {
            a("suivi", "clock", "Suivi", "btn")
        } else {
            String::new()
        },
        i(v[4]),
        if v[0] == "tickets" {
            "Données du ticket"
        } else {
            "Informations"
        }
    );
    for (d, val) in rows {
        write!(
            s,
            "<div class=ligne><span>{d}</span><b>{}</b></div>",
            badge(val)
        )
        .unwrap()
    }
    s + "</div></div>"
}
fn complement(v: &Vue, reg: &[Entree]) -> String {
    let mut s = String::new();
    if matches!(
        v[0],
        "tickets" | "Postes" | "identite" | "discussion" | "Annuaire" | "Accueil"
    ) {
        write!(s,r##"<div class=barre><b class=avatar>{}</b><strong>Relais</strong><small>3 sources · 10 h 17</small><em></em>{}</div>
 <p class=synthese>Le compte de Camille Martin apparaît sur <b>deux postes</b>. Le ticket cite le poste du Centre. Vérifiez le choix avant d’ouvrir sa fiche.</p>
 <div class=liens>{}{}{}{}{}</div><div class=mini><a href="#Accueil">{} PC-LAB-0007 <span>Centre · cité dans #42</span><em></em>{}{}</a><a href="#Postes">{} PC-LAB-0021 <span>Est · dernier contact hier</span><em></em>{}{}</a></div><div class=barre>{}{}</div>"##,i("spark"),a("discussion","chat","Voir la conversation","btn"),a("tickets","ticket","#42","btn"),i("arrow"),a("Annuaire","user","Camille Martin","btn"),i("arrow"),a("equipes","users","Finances","btn"),i("pc"),badge("Joignable"),i("right"),i("pc"),badge("Hors ligne"),i("right"),a("identite","link","Examiner les liens","btn soft"),a("plans","list","Détail du plan","btn")).unwrap()
    } else {
        let mut items = reg.iter().filter(|r| r[5] == v[0]).peekable();
        if items.peek().is_some() {
            write!(s,"<div class=barre><strong>{} · registre source</strong><em></em>{}</div><div class=registre>",v[1],a("catalogue","list","Registre complet","btn")).unwrap();
            for r in items.take(5) {
                write!(s,"<div><div class=barre><b>{}</b><em></em><small>{}</small></div><span>{}</span></div>",e(r[2]),e(r[4]),e(r[3])).unwrap()
            }
            s.push_str("</div>");
        } else {
            write!(
                s,
                "<h2>{} Contexte de travail</h2><p>{}</p>",
                i("spark"),
                v[9]
            )
            .unwrap();
            for (href, ic, txt, val) in [
                ("droits", "shield", "Droits", "Lecture seule"),
                ("liens", "link", "Session", "Démonstration"),
                ("journal", "clock", "Traçabilité", "Journal local"),
            ] {
                write!(
                    s,
                    "<div class=ligne>{}<b>{val}</b></div>",
                    a(href, ic, txt, "")
                )
                .unwrap()
            }
        }
    }
    s
}
fn contenu(v: &Vue, vues: &[Vue], reg: &[Entree]) -> String {
    match v[0] {
        "repertoire" => format!(
            "<div class=plein><h1>Explorer les {} maquettes</h1><p>Choisissez une vue ou passez de l’une à l’autre avec les flèches du bandeau. Les liens changent d’écran. Les champs et données sont fictifs.</p><div class=directory>{}</div></div>",
            vues.len() - 2,
            groupes(&vues[..vues.len() - 2], "", true)
        ),
        "catalogue" => {
            if reg.is_empty() {
                return "<div class=plein><h1>Registre des fonctions</h1><p>Aucun fichier catalogue.tsv fourni pour ce rendu. Les maquettes restent accessibles dans Toutes les vues.</p></div>".to_string();
            }
            let mut s = format!(
                "<div class=plein><h1>Registre des fonctions · {} entrées</h1><p>Le lien à droite ouvre la vue envisagée. Les états viennent des projets d’origine. Ce registre ne certifie ni la disponibilité des routes ni le portage dans SAUGE. Utilisez Ctrl + F ou ⌘ F pour chercher.</p><table><thead><tr><th>Produit</th><th>Famille</th><th>Clé</th><th>Description ou paramètres</th><th>État source</th><th>Vue proposée</th></tr></thead><tbody>",
                reg.len()
            );
            for r in reg {
                let dest = vues.iter().find(|v| v[0] == r[5]).expect("Vue absente");
                write!(s,"<tr><td>{}</td><td>{}</td><td>{}</td><td>{}<small>{}</small></td><td>{}</td><td>{}</td></tr>",e(r[0]),e(r[1]),e(r[2]),e(r[3]),e(r[7]),e(r[4]),a(dest[0],"arrow",dest[3],"")).unwrap();
            }
            s + "</tbody></table></div>"
        }
        _ => {
            let grand = volet(
                v[3],
                v[4],
                "principal",
                if v[0] == "discussion" {
                    discussion()
                } else {
                    grille(v)
                },
            );
            let haut = volet(
                match v[0] {
                    "tickets" | "discussion" => "Fiche du ticket",
                    "Postes" => "Fiche du poste",
                    "identite" => "Identité vérifiée",
                    _ => "Détail",
                },
                "list",
                "fiche",
                fiche(v),
            );
            let bas = volet(
                if matches!(
                    v[0],
                    "tickets" | "Postes" | "identite" | "discussion" | "Annuaire" | "Accueil"
                ) {
                    "Correspondances · Assistant IA"
                } else {
                    "Fonctions et contrôles"
                },
                "spark",
                "suivi",
                complement(v, reg),
            );
            format!("<div class=trio>{grand}{haut}{bas}</div>")
        }
    }
}
pub fn generer(out: &Path, source: &str) -> std::io::Result<()> {
    let mut reg: Vec<Entree> = Vec::new();
    if !source.is_empty() {
        let mut lines = source.lines();
        if !lines
            .next()
            .is_some_and(|s| s.starts_with("Produit\tFamille\tClé\t"))
        {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "En-tête de catalogue inconnu",
            ));
        }
        for line in lines {
            reg.push(
                line.split('\t')
                    .collect::<Vec<_>>()
                    .try_into()
                    .map_err(|_| {
                        std::io::Error::new(
                            std::io::ErrorKind::InvalidData,
                            "Huit colonnes attendues",
                        )
                    })?,
            );
        }
    }
    let mut vues: Vec<Vue> = include_str!("vues.txt")
        .lines()
        .map(|s| s.split('|').collect::<Vec<_>>().try_into().unwrap())
        .collect();
    for ligne in &reg {
        if !vues.iter().any(|v| v[0] == ligne[5]) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Destination du catalogue absente",
            ));
        }
    }
    for (id, nom) in [
        ("repertoire", "Toutes les vues"),
        ("catalogue", "Registre des fonctions"),
    ] {
        vues.push([
            id, "SAUGE", "Bureau", nom, "grid", "", "", "", "", "", "tickets", "Retour",
        ]);
    }
    let mut html = format!(
        r#"<!doctype html><html lang="fr"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; img-src data:"><title>SAUGE · Bureau de support</title><style>{}</style><body>{}<input type=checkbox aria-label="Thème sombre" id=nuit>"#,
        include_str!("style.css"),
        sprite()
    );
    for (n, v) in vues.iter().enumerate() {
        html += &cadre(v, &vues, n, reg.len());
        html += &contenu(v, &vues, &reg);
        html += &pied(v, reg.len())
    }
    std::fs::write(out, html.as_bytes())
}
fn suites(v: &Vue) -> String {
    let liste = match v[2] {
        "Ticket et suivi" | "Assistance" => ["tickets", "suivi", "panier", "agenda", "travail"],
        "Interventions" => ["planning", "agenda", "tournees", "materiel", "referentiel"],
        "Données" | "Administration" | "Pilotage" => [
            "collecte",
            "bibliotheque",
            "historique",
            "rapports",
            "sauvegardes",
        ],
        "Parc" | "Poste Windows" | "Agent WAPT" => {
            ["Postes", "Accueil", "Inventaire", "Service", "Journaux"]
        }
        "Annuaire" | "Correspondances" => {
            ["identite", "equipes", "Annuaire", "Postes", "discussion"]
        }
        "Déploiement" | "Serveur WAPT" | "Analyse" => {
            ["Depot", "Lots", "deploiement", "Operations", "journal"]
        }
        "Configuration" | "Bureau" => [
            "connexion",
            "droits",
            "Reglages",
            "fenetres",
            "personnaliser",
        ],
        _ => ["conversations", "liens", "plans", "accords", "journal"],
    };
    let mut s = String::from("<div class=suites><h2>Vues associées</h2><div>");
    for id in liste.into_iter().filter(|k| *k != v[0]).take(4) {
        if let Some(r) = include_str!("vues.txt")
            .lines()
            .find(|r| r.split('|').next() == Some(id))
        {
            let c: Vec<_> = r.split('|').collect();
            write!(
                s,
                r##"<a class=btn href="#{id}">{}{}<em></em>{}</a>"##,
                i(c[4]),
                c[3],
                i("right")
            )
            .unwrap();
        }
    }
    s + "</div></div>"
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vues_et_raccourcis() {
        let vues: Vec<_> = include_str!("vues.txt")
            .lines()
            .map(|l| l.split('|').collect::<Vec<_>>())
            .collect();
        assert_eq!(vues.len(), 79);
        for v in &vues {
            assert_eq!(v.len(), 12);
            assert_eq!(vues.iter().filter(|w| w[0] == v[0]).count(), 1);
            assert!(v[10] == "repertoire" || vues.iter().any(|w| w[0] == v[10]));
            assert!(sprite().contains(&format!("id=\"i-{}\"", v[4])));
            for row in &v[5..9] {
                assert_eq!(row.split(" · ").count(), 5, "{}", v[0])
            }
        }
        for (nom, n) in [
            ("WAPTEXT", 39),
            ("GLPI Pilot", 24),
            ("SAUGE", 6),
            ("Relais", 10),
        ] {
            assert_eq!(vues.iter().filter(|r| r[1] == nom).count(), n)
        }
    }
    #[test]
    fn rendu_local() {
        let out = std::env::temp_dir().join(format!("sauge-{}-maquette.html", std::process::id()));
        let h = "Produit\tFamille\tClé\tLibellé\tÉtat source\tVue proposée\tRéférence\tDétail\n";
        assert!(generer(&out, "x").is_err());
        assert!(generer(&out, &format!("{h}un\tdeux")).is_err());
        assert!(generer(&out, &format!("{h}X\tY\tZ\tW\tA\tabsent\tB\tC")).is_err());
        generer(
            &out,
            &format!("{h}X\tY\tZ\t<script>test</script>\tA\ttickets\tB\tC"),
        )
        .unwrap();
        let s = std::fs::read_to_string(&out).unwrap();
        std::fs::remove_file(out).unwrap();
        assert!(!s.contains("<script"));
        assert!(s.contains("&lt;script&gt;"));
        assert!(!s.contains("https://"));
        assert_eq!(s.matches("<article id=").count(), 81);
        let ids: std::collections::BTreeSet<_> = s
            .split("id=\"")
            .skip(1)
            .map(|a| a.split('"').next().unwrap())
            .collect();
        for a in s.split("href=\"#").skip(1) {
            let id = a.split('"').next().unwrap();
            assert!(ids.contains(id), "{id}");
        }
    }
}
