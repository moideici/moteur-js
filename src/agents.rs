//! Agents de test262 (`$262.agent`) : un fil et un moteur chacun, qui se partagent des tampons et se
//! parlent par des rapports.
use crate::natif::a;
use crate::partage::{self, fils, Bloc};
use crate::tas::*;
use crate::vm::{Res, Vm};
use std::collections::VecDeque;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Instant;

type Envoi = (Arc<Bloc>, Sender<()>);
/// Ce que partagent l'agent principal et ceux qu'il a lancés.
struct Commun {
    debut: Instant,
    rapports: Mutex<VecDeque<String>>,
    agents: Mutex<Vec<Sender<Envoi>>>,
}
pub struct Salon {
    commun: Arc<Commun>,
    /// Pour un agent lancé : ce que le principal lui diffuse.
    boite: Option<Receiver<Envoi>>,
}
fn salon(m: &mut Vm) -> &mut Salon {
    fils(m).agents.get_or_insert_with(|| Salon { commun: Arc::new(Commun { debut: Instant::now(), rapports: Default::default(), agents: Default::default() }), boite: None })
}

/// `$262.agent.start(source)`
pub fn demarrer(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let v = a(m, b, n, 0);
    let src = m.rust(v);
    let commun = salon(m).commun.clone();
    let (tx, rx) = channel();
    commun.agents.lock().unwrap().push(tx);
    let fil = std::thread::Builder::new().name("agent".into()).spawn(move || {
        let mut m = Vm::new();
        fils(&mut m).agents = Some(Salon { commun, boite: Some(rx) });
        m.global_test262();
        if let Err(e) = m.executer(&src) {
            eprintln!("agent : {e}");
        }
        m.vider_taches_et_attendre();
    });
    if fil.is_err() {
        return Err(m.erreur("Error: agent thread"));
    }
    Ok(INDEF)
}
/// `$262.agent.broadcast(sab)` : rend la main quand chaque agent l'a reçu.
pub fn diffuser(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let o = a(m, b, n, 0);
    let Some(bloc) = partage::extraire(m, o) else { return Err(m.erreur("TypeError: broadcast needs a SharedArrayBuffer")) };
    let commun = salon(m).commun.clone();
    let (recu, attente) = channel();
    for x in commun.agents.lock().unwrap().iter() {
        // Un agent parti ne reçoit plus rien.
        let _ = x.send((bloc.clone(), recu.clone()));
    }
    drop(recu);
    while attente.recv().is_ok() {}
    Ok(INDEF)
}
/// Dans un agent : attend une diffusion et branche le `SharedArrayBuffer` vide donné sur son bloc.
pub fn recevoir(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let o = a(m, b, n, 0);
    let Some(envoi) = salon(m).boite.as_ref().and_then(|x| x.recv().ok()) else { return Ok(FAUX) };
    partage::recevoir(m, o, envoi.0);
    drop(envoi.1);
    Ok(VRAI)
}
/// `$262.agent.report(texte)`
pub fn rapporter(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let v = a(m, b, n, 0);
    let s = m.rust(v);
    salon(m).commun.rapports.lock().unwrap().push_back(s);
    Ok(INDEF)
}
/// `$262.agent.getReport()` : `null` s'il n'y en a pas.
pub fn rapport(m: &mut Vm, _: u32, _: u32, _: bool) -> Res {
    let x = salon(m).commun.rapports.lock().unwrap().pop_front();
    Ok(match x {
        Some(s) => m.t.texte(&s),
        None => NUL,
    })
}
/// `$262.agent.sleep(ms)`
pub fn dormir(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let v = a(m, b, n, 0);
    let x = m.num(v)?;
    std::thread::sleep(std::time::Duration::from_secs_f64(x.clamp(0.0, 1e7) / 1e3));
    Ok(INDEF)
}
/// `$262.agent.monotonicNow()` : en millisecondes, origine commune à tous les agents.
pub fn maintenant(m: &mut Vm, _: u32, _: u32, _: bool) -> Res {
    let d = salon(m).commun.debut.elapsed().as_secs_f64() * 1e3;
    Ok(m.t.nombre(d))
}
