#[cfg(feature = "inventaire")]
mod inventaire;
mod maquette;
mod rapprochement;
use std::path::Path;
fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    match args {
        [cmd] if cmd=="demo"=>{println!("{}",rapprochement::demo(None)?);Ok(())}
        [cmd,id] if cmd=="demo"=>{println!("{}",rapprochement::demo(Some(id.parse()?))?);Ok(())}
        [cmd, out, file] if cmd=="maquette"=>Ok(maquette::generer(Path::new(out),&std::fs::read_to_string(file)?)?),
        [cmd,out] if cmd=="maquette"=>Ok(maquette::generer(Path::new(out),"")?),
        [cmd,file,nom] if cmd=="chercher"=>{
         use std::io::{BufRead,BufReader,Write};
         let mut sortie=std::io::stdout().lock();
         for line in BufReader::new(std::fs::File::open(file)?).lines(){
          let line=line?;
          if line.rsplit_once('\t').is_some_and(|(_,key)|key.eq_ignore_ascii_case(nom)){writeln!(sortie,"{line}")?;}
         }
         Ok(())
        }
        #[cfg(feature = "inventaire")]
        [cmd, dir, roots @ ..] if cmd == "inventaire" => inventaire::extract(Path::new(dir), roots),
        _ => Err("sauge demo [7|21] | sauge maquette FICHIER.html [catalogue.tsv] | sauge chercher symboles.tsv NOM | sauge inventaire DOSSIER GLPI WAPTEXT RELAIS".into()),
    }
}
fn main() {
    if let Err(e) = run(&std::env::args().skip(1).collect::<Vec<_>>()) {
        eprintln!("{e}");
        std::process::exit(2)
    }
}
