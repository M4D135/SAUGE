# SAUGE

Bureau de support en préparation pour réunir GLPI Pilot, WAPTEXT et Relais. Le prototype présente 79 vues métier et deux écrans de navigation, un rapprochement local sur données fictives et un inventaire de code.

![Tickets et correspondances](apercus/tickets.png)

## Explorer le bureau

~~~sh
cargo run --locked -- maquette SAUGE.html
cargo run --locked -- demo
cargo run --locked -- demo 7
~~~

Ouvrir SAUGE.html dans un navigateur récent. Utiliser **Toutes les vues**, les onglets, les flèches et le sélecteur de thème. La page est autonome et ne demande aucune connexion. Les tableaux, filtres, commandes de fenêtre, formulaires et conversations représentent le parcours proposé. Les liens changent d’écran. Aucune action sur un parc ni génération de réponse par un modèle.

La démo Rust vérifie localement un compte qualifié, les trois droits illustratifs et la révision liée à l’accord. Le ticket 42 mentionne un poste mais deux ordinateurs correspondent au compte. Le choix reste explicite. Le groupe de traitement et l’équipe de l’annuaire sont distincts. Aucune écriture ni ouverture de fenêtre métier.

![Conversation de démonstration](apercus/assistant.png)

## Contrôler la couverture

~~~sh
cargo run --locked --features inventaire -- inventaire resultat chemin/glpi chemin/waptext chemin/relais
cargo run --locked -- chercher resultat/symboles.tsv Placement
cargo run --locked -- maquette SAUGE.html catalogue.tsv
~~~

L’inventaire exige trois dépôts Git locaux et un nouveau dossier de résultat. Il lit les objets de chaque révision HEAD. Il distingue les fichiers, les occurrences de noms, les déclarations estimées et les plages à relire. Les positions commencent à 1 et les colonnes sont en octets UTF-8. Les fichiers non reconnus restent répertoriés. L’analyse syntaxique ne garantit pas la couverture des macros, des variables dynamiques ou des liaisons à l’exécution. Les résultats restent locaux.

Un registre facultatif TSV à huit colonnes permet de relier les fonctions aux vues proposées. En-têtes dans l’ordre `Produit`, `Famille`, `Clé`, `Libellé`, `État source`, `Vue proposée`, `Référence`, `Détail`. La sixième colonne correspond au premier champ de src/vues.txt, casse comprise. La copie de travail complète de ce registre et l’inventaire des trois dépôts sont des livrables locaux.

## Validation

~~~sh
cargo fmt --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo test --locked --all-features
~~~

La reprise des fenêtres Windows, les véritables habilitations des connecteurs, les écritures métier, le pilote du modèle et la fusion des trois produits ne sont pas livrés par ce prototype. Le portage devra conserver leurs contrôles et leurs tests avant tout remplacement.
