//! Sorties comparées à celles de Node (tests/cas/*.txt), en fonctionnement normal et avec un ramassage
//! à presque chaque point sûr ; sauvegarde et reprise dans un autre processus.
//! À la demande : `node tests/hasard.js <binaire> <nombre> [graine]`.
use std::path::PathBuf;
use std::process::Command;

fn ici(p: &str) -> String {
    format!("{}/{p}", env!("CARGO_MANIFEST_DIR"))
}
fn lancer(a: &[&str]) -> (String, bool) {
    let r = Command::new(env!("CARGO_BIN_EXE_moteur-js")).env("TZ", "UTC").args(a).output().unwrap();
    (String::from_utf8(r.stdout).unwrap(), r.status.success())
}
/// Retire les durées, seules valeurs qui changent d'une fois à l'autre.
fn sans_temps(s: &str) -> Vec<String> {
    s.lines().map(|l| format!("{} {}", l.split(' ').next().unwrap(), l.split("total").nth(1).unwrap_or(""))).collect()
}
fn temp(n: &str, s: &str) -> String {
    let p: PathBuf = std::env::temp_dir().join(format!("mjs-{}-{n}", std::process::id()));
    if !s.is_empty() {
        std::fs::write(&p, s).unwrap();
    }
    p.to_str().unwrap().into()
}

#[test]
fn comme_node() {
    for c in ["langage", "zeros", "sorties", "bibli", "langage2", "promesses", "bigint", "evaluer", "perce", "fonctions", "creux", "entiers", "tampons", "ressources", "terminaux"] {
        let att = std::fs::read_to_string(ici(&format!("tests/cas/{c}.txt"))).unwrap();
        let f = ici(&format!("tests/cas/{c}.js"));
        assert_eq!(lancer(&[&f]).0, att, "{c}");
        assert_eq!(lancer(&["--torture", &f]).0, att, "{c} sous torture");
        // Code compilé gardé, puis relu.
        let d = temp(&format!("depot-{c}"), "");
        for i in 0..2 {
            assert_eq!(std::path::Path::new(&d).exists(), i == 1);
            assert_eq!(lancer(&["--depot", &d, &f]).0, att, "{c}, dépôt {i}");
        }
        // Fichier abîmé : recompilé.
        for x in std::fs::read_dir(&d).unwrap() {
            let x = x.unwrap().path();
            let mut b = std::fs::read(&x).unwrap();
            let n = b.len() / 2;
            b[n] ^= 1;
            std::fs::write(&x, b).unwrap();
        }
        assert_eq!(lancer(&["--depot", &d, &f]).0, att, "{c}, dépôt abîmé");
        std::fs::remove_dir_all(&d).ok();
    }
}

#[test]
fn agents() {
    let att = std::fs::read_to_string(ici("tests/cas/agents.txt")).unwrap();
    assert_eq!(lancer(&["--test262", &ici("tests/cas/agents.js")]).0, att);
}

/// L'option des appels terminaux ne vaut que si on la demande.
#[test]
fn appels_terminaux_en_option() {
    let f = temp("terminaux.js", "\"use strict\"; function f(n) { return n ? f(n - 1) : 'fin' } print(f(100000));");
    assert!(!lancer(&[&f]).1);
    assert_eq!(lancer(&["--appels-terminaux", &f]).0, "fin\n");
}

/// Le chemin rapide s'enchaîne par appels terminaux : la pile ne doit pas grandir avec le nombre d'instructions.
#[test]
fn pile_constante() {
    let att = std::fs::read_to_string(ici("tests/cas/pile.txt")).unwrap();
    assert_eq!(lancer(&[&ici("tests/cas/pile.js")]).0, att);
}

/// Empreintes trouvées par V8, SpiderMonkey, JavaScriptCore et QuickJS.
const CLICS: &str = "serie('montage', tout, 1); serie('tout', tout, 30); serie('un', un, 30);";
const SUITE: &str = "serie('inverse', inverse, 20); serie('tout', tout, 10);";
const ATTENDU: [&str; 5] = [
    "montage  500500 empreinte 1627160480 1000/0/4000",
    "tout  530500 empreinte -904597600 31000/0/72571",
    "un  530530 empreinte -938446798 31030/29970/72639",
    "inverse  530530 empreinte -16436620 31030/49970/72639",
    "tout  540530 empreinte -427654606 41030/49970/95497",
];

#[test]
fn react_repris_ailleurs() {
    let noyau = ici("bench/react-noyau.js");
    let (a, b, img) = (temp("a.js", CLICS), temp("b.js", SUITE), temp("i.img", ""));
    let (s, ok) = lancer(&[&noyau, &a, "--sauver", &img]);
    assert!(ok, "{s}");
    assert_eq!(sans_temps(&s), ATTENDU[..3]);
    let (s, ok) = lancer(&["--charger", &img, &b]);
    assert!(ok, "{s}");
    assert_eq!(sans_temps(&s), ATTENDU[3..]);
    // Un octet changé, où que ce soit, ou un fichier tronqué : refus.
    let bon = std::fs::read(&img).unwrap();
    let x = temp("x.img", "");
    for p in [0, 9, 42, 60, 4999, bon.len() / 2, bon.len() - 1] {
        let mut m = bon.clone();
        m[p] ^= 1;
        std::fs::write(&x, m).unwrap();
        assert!(!lancer(&["--charger", &x]).1, "octet {p}");
    }
    std::fs::write(&x, &bon[..bon.len() - 5]).unwrap();
    assert!(!lancer(&["--charger", &x]).1);
}

#[test]
fn erreurs_sans_plantage() {
    for (s, m) in [("null.x", "Cannot read"), ("(function f() { f(); })()", "call stack"), ("throw 1", "1"), ("class A extends Object { constructor() { (() => super())(); } } new A()", "non géré"), ("throw 10n ** 3n", "1000"), ("let = = 3", "SyntaxError")] {
        let (r, ok) = lancer(&[&temp("e.js", s)]);
        assert!(!ok && r.contains(m), "{s} → {r}");
    }
}

/// Au premier niveau et par eval indirect, même stricts, `this` est l'objet global ; l'eval direct garde celui de l'appelant.
#[test]
fn this_strict() {
    let s = r#""use strict";
const G = globalThis, q = x => x === G ? 'g' : x === undefined ? 'u' : typeof x, o = { m() { return eval('this') === o; } };
throw [q(this), q((0, eval)('"use strict";this')), q(G.eval('this')), q(eval('this')), q((() => this)()),
    q(function () { return this; }()), q(function () { return eval('this'); }()), q(function () { return eval('(function () { return this; })()'); }()),
    q(function () { return (0, eval)('this'); }()), q(Function('"use strict";return this')()), q(Function('return this')()), o.m(), eval(42)].join(' ')"#;
    let (r, _) = lancer(&[&temp("this.js", s)]);
    assert!(r.contains("g g g g g u u u g u g true 42"), "{r}");
}

/// Plus de 65 536 lectures et écritures dans une fonction : les caches se partagent.
#[test]
fn beaucoup_de_proprietes() {
    let mut s = String::from("function f(o) { var t = 0;\n");
    for i in 0..50000 {
        s += &format!("o.p{k}={k}; t += o.p{k} + ({{a: 1, b: o}}).b.p{k};\n", k = i % 500);
    }
    s += "return t } var o = {}; print([f(o), f(o), Object.keys(o).length].join(' '))";
    let f = temp("caches.js", &s);
    assert_eq!(lancer(&[&f]).0, "24950000 24950000 500\n");
    assert_eq!(lancer(&["--torture", &f]).0, "24950000 24950000 500\n");
}

/// Un bloc de plus de 32 000 instructions : la fonction est recompilée avec des sauts longs.
#[test]
fn sauts_longs() {
    let bloc: String = (0..12000).map(|i| format!("o.p{k} = (o.p{k} || 0) + 1; t += o.p{k};\n", k = i % 500)).collect();
    let s = format!("var o = {{}}, t = 0; function f(x) {{ if (x) {{\n{bloc} }} for (var i = 0; i < 3; i++) {{ if (i) continue;\n{bloc} }} return t }} f(1); if (t) {{\n{bloc} }} print(t);");
    let f = temp("long.js", &s);
    assert_eq!(lancer(&[&f]).0, "1314000\n");
}
