//! Cartographie reproductible depuis les objets Git, sans valeurs ni chaînes saisies.
use std::fs::File;
use std::{
    collections::BTreeMap,
    io::{self, BufRead, BufReader, BufWriter, Read, Write},
    path::Path,
    process::{Command, Stdio},
};
use tree_sitter::{Node, Parser};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn category(n: Node) -> Option<&'static str> {
    let p = n.parent()?;
    let key = n.kind();
    if key == "variable" {
        return Some("Variable");
    }
    if !matches!(
        key,
        "identifier"
            | "field_identifier"
            | "property_identifier"
            | "type_identifier"
            | "shorthand_property_identifier_pattern"
            | "shorthand_property_identifier"
            | "namespace_identifier"
            | "metavariable"
            | "simple_name"
            | "function_name"
    ) {
        return None;
    }
    let named = |field| p.child_by_field_name(field) == Some(n);
    let kind = match p.kind() {
        "function_item"
        | "function_signature_item"
        | "method_declaration"
        | "constructor_declaration"
        | "method_definition"
        | "function_declaration"
        | "local_function_statement"
        | "function_definition"
        | "generator_function_declaration"
        | "function_expression"
            if named("name") || key == "function_name" =>
        {
            "Fonction"
        }
        "variable_declarator"
            if named("name")
                && p.child_by_field_name("value").is_some_and(|v| {
                    matches!(v.kind(), "arrow_function" | "function_expression")
                }) =>
        {
            "Fonction"
        }
        "pair"
            if named("key")
                && p.child_by_field_name("value").is_some_and(|v| {
                    matches!(v.kind(), "arrow_function" | "function_expression")
                }) =>
        {
            "Fonction"
        }
        "field_declaration"
        | "property_declaration"
        | "field_definition"
        | "public_field_definition"
            if named("name") || named("property") =>
        {
            "Champ"
        }
        "parameter" | "optional_parameter" | "typed_parameter" | "default_parameter"
        | "formal_parameters" | "parameters" | "lambda_parameter"
            if named("name") || named("pattern") || !named("type") =>
        {
            "Paramètre"
        }
        "const_item" | "static_item" | "enum_variant" | "enum_member_declaration"
            if named("name") =>
        {
            "Constante"
        }
        "variable_declarator"
        | "let_declaration"
        | "declaration_pattern"
        | "single_variable_designation"
        | "for_expression"
        | "for_statement"
        | "assignment"
        | "catch_clause"
        | "foreach_statement"
        | "let_condition"
            if named("name") || named("pattern") || named("left") || named("parameter") =>
        {
            "Variable"
        }
        "field_pattern"
        | "shorthand_property_identifier_pattern"
        | "tuple_pattern"
        | "tuple_struct_pattern"
        | "array_pattern"
        | "object_pattern"
        | "slice_pattern"
        | "pattern_list"
        | "closure_parameters"
            if !named("type") =>
        {
            "Liaison"
        }
        "type_item"
        | "struct_item"
        | "enum_item"
        | "trait_item"
        | "class_declaration"
        | "interface_declaration"
        | "enum_declaration"
        | "record_declaration"
        | "struct_declaration"
        | "class_definition"
            if named("name") =>
        {
            "Type"
        }
        _ => "Identifiant",
    };
    Some(kind)
}

fn scan(
    parser: &mut Parser,
    src: &[u8],
    prefix: &str,
    out: &mut impl Write,
    gaps: &mut impl Write,
) -> Result<(usize, usize, usize)> {
    let tree = parser.parse(src, None).ok_or("Analyse interrompue")?;
    let mut walk = tree.walk();
    let (mut count, mut decl, mut errors) = (0, 0, 0);
    loop {
        let n = walk.node();
        if n.is_error() || n.is_missing() {
            errors += 1;
            let (a, b) = (n.start_position(), n.end_position());
            let kind = if n.is_error() {
                "fragment non reconnu"
            } else {
                "élément attendu"
            };
            writeln!(
                gaps,
                "{prefix}\t{}\t{}\t{}\t{}\t{kind}",
                a.row + 1,
                a.column + 1,
                b.row + 1,
                b.column + 1
            )?;
        }
        if let Some(kind) = category(n) {
            let raw = n.utf8_text(src)?;
            let text = raw
                .strip_prefix("r#")
                .unwrap_or(raw)
                .trim_start_matches('$');
            if !text.is_empty()
                && text.len() <= 256
                && text
                    .chars()
                    .all(|c| c.is_alphanumeric() || "_#@$-".contains(c))
            {
                let pos = n.start_position();
                writeln!(
                    out,
                    "{prefix}\t{}\t{}\t{kind}\t{text}",
                    pos.row + 1,
                    pos.column + 1
                )?;
                count += 1;
                decl += usize::from(kind != "Identifiant");
            }
        }
        if walk.goto_first_child() {
            continue;
        }
        while !walk.goto_next_sibling() {
            if !walk.goto_parent() {
                return Ok((count, decl, errors));
            }
        }
    }
}

fn streams(dir: &Path, file: &str, header: &str) -> Result<BufWriter<File>> {
    let mut out = BufWriter::new(File::create_new(dir.join(file))?);
    writeln!(out, "{header}")?;
    Ok(out)
}

pub fn extract(dir: &Path, roots: &[String]) -> Result<()> {
    if roots.len() != 3 {
        return Err("Indiquer les dépôts GLPI Pilot, WAPTEXT et Relais dans cet ordre.".into());
    }
    std::fs::create_dir(dir)?;
    let mut files = streams(
        dir,
        "fichiers.tsv",
        "Produit\tFichier\tObjet Git\tOctets\tAnalyse\tOccurrences\tDéclarations\tErreurs de syntaxe",
    )?;
    let mut symbols = streams(
        dir,
        "symboles.tsv",
        "Produit\tFichier\tLigne\tColonne UTF-8\tCatégorie\tNom",
    )?;
    let mut versions = streams(
        dir,
        "revisions.tsv",
        "Produit\tRévision\tFichiers\tAnalysés\tOccurrences\tDéclarations\tErreurs de syntaxe",
    )?;
    let mut gaps = streams(
        dir,
        "a-relire.tsv",
        "Produit\tFichier\tDébut ligne\tDébut colonne UTF-8\tFin ligne\tFin colonne UTF-8\tMotif",
    )?;
    let mut parsers = BTreeMap::new();
    for (name, grammar) in [
        ("Rust", tree_sitter_rust::LANGUAGE),
        ("JavaScript", tree_sitter_javascript::LANGUAGE),
        ("C#", tree_sitter_c_sharp::LANGUAGE),
        ("Python", tree_sitter_python::LANGUAGE),
        ("PowerShell", tree_sitter_powershell::LANGUAGE),
    ] {
        let mut p = Parser::new();
        p.set_language(&grammar.into())?;
        parsers.insert(name, p);
    }
    for (label, root) in ["GLPI Pilot", "WAPTEXT", "Relais"].into_iter().zip(roots) {
        let git = |args: &[&str]| {
            let mut c = Command::new("git");
            c.current_dir(root).args(args);
            c
        };
        let run = |args: &[&str]| -> Result<Vec<u8>> {
            let r = git(args).output()?;
            if !r.status.success() {
                return Err("Lecture du dépôt impossible".into());
            }
            Ok(r.stdout)
        };
        let rev = String::from_utf8(run(&["rev-parse", "--verify", "HEAD^{commit}"])?)?;
        let rev = rev.trim();
        let tree = String::from_utf8(run(&["ls-tree", "-rzl", rev])?)?;
        let mut reader = git(&["cat-file", "--batch"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let mut input = reader.stdin.take().ok_or("Git indisponible")?;
        let mut stream = BufReader::new(reader.stdout.take().ok_or("Lecture impossible")?);
        let (mut total, mut parsed, mut seen, mut decls, mut errors) = (0, 0, 0, 0, 0);
        for entry in tree.split_terminator('\0') {
            let (meta, path) = entry.split_once('\t').ok_or("Fichier illisible")?;
            if path.contains(['\n', '\t', '\r']) || path.starts_with(['=', '+', '-', '@']) {
                return Err("Nom de fichier non exportable".into());
            }
            let info: Vec<_> = meta.split_whitespace().collect();
            let [mode, _, sha, size] = info[..] else {
                return Err("Objet Git invalide".into());
            };
            let lang = match path
                .rsplit('.')
                .next()
                .unwrap_or("")
                .to_ascii_lowercase()
                .as_str()
            {
                "rs" => "Rust",
                "js" | "cjs" | "mjs" => "JavaScript",
                "cs" => "C#",
                "py" => "Python",
                "ps1" | "psm1" => "PowerShell",
                "html" | "htm" => "HTML",
                "css" => "CSS",
                _ => "Inventorié",
            };
            let (mut count, mut decl, mut err) = (0, 0, 0);
            if mode.starts_with("100") && lang != "Inventorié" {
                writeln!(input, "{sha}")?;
                input.flush()?;
                let mut header = String::new();
                stream.read_line(&mut header)?;
                if header.trim() != format!("{sha} blob {size}") {
                    return Err("Divergence avec Git".into());
                }
                let n = size.parse::<usize>()?;
                if n > 64 * 1024 * 1024 {
                    return Err("Fichier source supérieur à 64 Mio".into());
                }
                let mut data = vec![0; n + 1];
                stream.read_exact(&mut data)?;
                data.truncate(n);
                let prefix = format!("{label}\t{path}");
                if let Some(p) = parsers.get_mut(lang) {
                    (count, decl, err) = scan(p, &data, &prefix, &mut symbols, &mut gaps)?;
                } else if lang == "HTML" {
                    let mut js = vec![b' '; data.len()];
                    for (i, c) in data.iter().enumerate() {
                        if *c == b'\n' {
                            js[i] = *c;
                        }
                    }
                    let source = std::str::from_utf8(&data)?;
                    let mut start = 0;
                    while let Some(off) = source[start..].find("<script") {
                        let tag = start + off;
                        let Some(i) = source[tag..].find('>') else {
                            break;
                        };
                        let begin = tag + i + 1;
                        let Some(j) = source[begin..].find("</script>") else {
                            break;
                        };
                        if !source[tag..begin].contains("application/json") {
                            js[begin..begin + j].copy_from_slice(&data[begin..begin + j]);
                        }
                        start = begin + j + 9;
                    }
                    (count, decl, err) = scan(
                        parsers.get_mut("JavaScript").unwrap(),
                        &js,
                        &prefix,
                        &mut symbols,
                        &mut gaps,
                    )?;
                } else {
                    for (row, line) in std::str::from_utf8(&data)?.lines().enumerate() {
                        for (i, _) in line.match_indices("--") {
                            let key: String = line[i + 2..]
                                .chars()
                                .take_while(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
                                .collect();
                            if !key.is_empty()
                                && line[i + 2 + key.len()..].trim_start().starts_with(':')
                            {
                                writeln!(
                                    symbols,
                                    "{prefix}\t{}\t{}\tVariable CSS\t--{key}",
                                    row + 1,
                                    i + 1
                                )?;
                                count += 1;
                                decl += 1;
                            }
                        }
                    }
                }
                parsed += 1;
            }
            writeln!(
                files,
                "{label}\t{path}\t{sha}\t{size}\t{lang}\t{count}\t{decl}\t{err}"
            )?;
            total += 1;
            seen += count;
            decls += decl;
            errors += err;
        }
        drop(input);
        if !reader.wait()?.success() {
            return Err(io::Error::other("Lecture Git incomplète").into());
        }
        writeln!(
            versions,
            "{label}\t{rev}\t{total}\t{parsed}\t{seen}\t{decls}\t{errors}"
        )?;
        println!(
            "{label} · {parsed}/{total} fichiers analysés · {seen} occurrences · {errors} erreurs de syntaxe"
        );
    }
    files.flush()?;
    symbols.flush()?;
    gaps.flush()?;
    versions.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sans_valeurs() {
        let mut p = Parser::new();
        p.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
        let mut out = Vec::new();
        let mut gaps = Vec::new();
        let (_, decl, err) = scan(
            &mut p,
            br#"fn chercher(nom:&str){let exemple="VALEUR_A_EXCLURE";}"#,
            "Test",
            &mut out,
            &mut gaps,
        )
        .unwrap();
        let s = String::from_utf8(out).unwrap();
        assert!(s.contains("Fonction\tchercher"));
        assert!(s.contains("Variable\texemple"));
        assert!(!s.contains("VALEUR_A_EXCLURE"));
        assert!(decl >= 3);
        assert_eq!(err, 0);
        let (_, _, err) = scan(&mut p, b"fn ( {", "Test", &mut Vec::new(), &mut gaps).unwrap();
        assert!(err > 0);
        assert!(!gaps.is_empty());
    }
}
