# moteur-js

Interpréteur JavaScript expérimental, sans JIT, dont toute la mémoire se sauvegarde et se reprend d'un bloc.
C'est le moteur par défaut d'un prototype de navigateur, développé à part, qui le relie au DOM.

```
moteur-js fichier.js…                         exécute dans la même portée globale
moteur-js a.js --sauver etat.img              puis, dans un autre processus :
moteur-js --charger etat.img b.js
moteur-js --depot dossier a.js                 garde et réutilise le code compilé
moteur-js --torture a.js                      ramasse-miettes à presque chaque point sûr (tests)
```

## Idées
- **Références relatives de 32 bits** (`tas.rs`). Le tas vit dans une réserve de 4 Gio d'adresses, allouée au fil des besoins. Rien n'y dépend
  de l'adresse de la réserve : l'image est le tas tel quel, projeté en copie à l'écriture. L'adressage aléatoire (ASLR) reste actif.
  Une référence abîmée reste dans la réserve.
- **Tout est dans le tas** : objets, formes, instructions, caches, table des textes. Seuls l'en-tête et les racines sont à part.
- **Formes partagées et caches** (`vm.rs`) : un objet coûte 12 octets plus 4 par propriété. Deux formes mémorisées par accès, prototypes compris.
- **Fonctions courantes en Rust** (`natif.rs`) : `map`, `filter`, `reduce`… avancent pas à pas ; l'interpréteur exécute lui-même la fonction de
  rappel, sans empiler d'appel Rust.
- **Ramassage** : jeune génération de 1 Mio copiée vers l'ancienne, elle-même recopiée. Il n'a lieu qu'aux points sûrs (appel, fin de tour de boucle) :
  le code natif n'a rien à protéger.

## En option, ou seulement à la demande
- **Appels terminaux** : éteints par défaut. La directive `"use tail calls"` en tête d'un script ou d'une fonction les demande
  (code strict seulement) ; `--appels-terminaux` les allume partout. Éteints, le code produit est le même qu'avant.
- **Mémoire partagée** (`partage.rs`) : un `SharedArrayBuffer` reste dans le tas tant qu'un seul fil le voit. Confié à un autre fil,
  ses octets passent dans un bloc à part, où `Atomics` devient atomique et où `wait`/`notify` endorment et réveillent les fils.
- **Fonctions endormies** : une fonction jamais appelée garde ses instructions sous forme serrée jusqu'à son premier appel ;
  les grandes sources sont comprimées au repos.

## Ce qui manque
WebAssembly. `Intl`, `Temporal`, `BigInt` et les modules sont là.
test262 (tout, sans exclusion) : 53323/53992, soit 98,76 %.
Une construction absente lève `non géré` ; l'hôte peut alors relancer la page avec un autre moteur.

## Sécurité
L'image est contrôlée (BLAKE3) contre l'accident, pas contre un attaquant qui peut écrire le fichier et recalculer le contrôle.
Le code repose sur beaucoup de `unsafe` : ne pas exécuter de script inconnu.

## Tests
`cargo test --release` : sorties de Node, normal et sous torture ; React repris dans un autre processus ; fichiers abîmés refusés.
`node tests/hasard.js <binaire> <nombre> [graine]` : programmes aléatoires contre Node. `tests/reduire.js` réduit un écart.
La suite officielle du langage : `node tests/test262.js <binaire> <dossier test262> [pas]` (dossier à cloner depuis `tc39/test262`).
Mesures : `docs/MOTEUR-JS.md` ; banc `bench/`, avec un extrait de React sous licence MIT.
