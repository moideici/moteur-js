//! moteur-js [--charger image] fichier.js… [--appeler nom] [--sauver image] [--depot dossier] [--memoire] [--attendre]
//! [--appels-terminaux]
use moteur_js::{image, vm::{rac, Vm}};
use std::path::Path;
use std::time::Instant;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut m: Option<Vm> = None;
    let mut i = 0;
    // Options qui valent pour le fichier suivant.
    let mut strict = false;
    let mut module = false;
    let echec = |e: String| -> ! {
        println!("ERR {e}");
        std::process::exit(1)
    };
    while i < a.len() {
        let suivant = a.get(i + 1).cloned().unwrap_or_default();
        match a[i].as_str() {
            "--charger" => {
                let t = Instant::now();
                m = Some(image::charger(Path::new(&suivant)).unwrap_or_else(|| echec("image refusée".into())));
                eprintln!("chargement {:.2} ms", t.elapsed().as_secs_f64() * 1e3);
                i += 1;
            }
            "--sauver" => {
                let t = Instant::now();
                let n = image::sauver(m.as_mut().unwrap(), Path::new(&suivant)).unwrap_or_else(|e| echec(e.to_string()));
                eprintln!("sauvegarde {:.2} ms, {n} octets", t.elapsed().as_secs_f64() * 1e3);
                i += 1;
            }
            // Garde ou retrouve le code compilé dans ce dossier.
            "--depot" => {
                m.get_or_insert_with(Vm::new).depot = Some(moteur_js::depot::Depot { dossier: suivant.into(), empreinte: [0; 32], seuil: 0, a_ecrire: vec![] });
                i += 1;
            }
            "--appeler" => {
                if let Err(e) = m.as_mut().unwrap().appeler_global(&suivant) {
                    echec(e)
                }
                i += 1;
            }
            // Ramasse à presque chaque point sûr.
            // `--torture=n` : tous les n octets alloués (moins de 4096).
            x if x.starts_with("--torture") => {
                let m = m.get_or_insert_with(Vm::new);
                m.t.jeune = x.split_once('=').and_then(|x| x.1.parse().ok()).unwrap_or(8);
                m.t.limite = 0;
            }
            // Hôte de test262 : `$262`.
            "--test262" => m.get_or_insert_with(Vm::new).global_test262(),
            "--strict" => strict = true,
            // Appels terminaux (désactivés par défaut).
            "--appels-terminaux" => m.get_or_insert_with(Vm::new).terminaux = true,
            "--module" => module = true,
            "--sans-attente" => m.get_or_insert_with(Vm::new).peut_attendre = false,
            "--memoire" => {
                let m = m.as_mut().unwrap();
                let (mi, ma) = (m.t.mineurs, m.t.majeurs);
                m.ramasser(true);
                eprintln!("tas vivant {} Ko, {mi} ramassages mineurs, {ma} majeurs", m.t.vivants().len() / 1024);
                #[cfg(feature = "compter")]
                {
                    let mut l: Vec<_> = m.ops.iter().enumerate().filter(|x| *x.1 > 0).collect();
                    l.sort_by_key(|x| std::cmp::Reverse(x.1));
                    let s: u64 = l.iter().map(|x| x.1).sum();
                    eprintln!("{s} instructions");
                    for (i, n) in l.into_iter().take(40) {
                        // SAFETY : seules des instructions valides ont été comptées.
                        eprintln!("{:5.1}% {:?}", *n as f64 * 100.0 / s as f64, unsafe { std::mem::transmute::<u16, moteur_js::code::Op>(i as u16) });
                    }
                }
                println!("PRET");
                std::thread::sleep(std::time::Duration::from_millis(1500));
            }
            f => {
                let mut s = std::fs::read_to_string(f).unwrap_or_else(|e| echec(format!("{f} : {e}")));
                if std::mem::take(&mut strict) {
                    s.insert_str(0, "\"use strict\";\n");
                }
                let m = m.get_or_insert_with(Vm::new);
                m.garder_textes = true;
                let chemin = std::path::absolute(f).map_or_else(|_| f.to_string(), |p| p.to_string_lossy().into_owned());
                m.disque = Some(chemin.clone());
                let module = std::mem::take(&mut module);
                let r = if module { m.executer_module(&chemin) } else { m.executer(&s) };
                let p = r.unwrap_or_else(|e| echec(e));
                m.depot.iter_mut().for_each(|d| d.ecrire());
                // La promesse d'un module reste une racine : son rejet est l'échec du fichier.
                m.rac[rac::HOTE] = if module { p } else { moteur_js::tas::INDEF };
                m.vider_taches_et_attendre().iter().for_each(|e| println!("{e}"));
                let p = m.rac[rac::HOTE];
                if let Some((2, v, _)) = moteur_js::promesse::etat(m, p) {
                    echec(m.decrire(v))
                }
                m.non_geres.drain(..).for_each(|e| eprintln!("non géré : {e}"));
            }
        }
        i += 1;
    }
}
