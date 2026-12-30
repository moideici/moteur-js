# Moteur JavaScript maison : étapes 0 et 1 (28 décembre 2026)

## Où part le temps d'un clic React
React 18, 1 000 lignes, V8 sans JIT : 78 % dans le code de React (fonctions courantes comprises), 11 % dans le DOM écrit en JavaScript, 2 % dans
le document simulé, 3 % dans l'appli. Dans QuickJS, l'interprétation pèse 45 % et le comptage de références au moins 15 %.
DOM et copies d'objets restent sous un quart : la priorité est l'accès aux propriétés, les appels et la mémoire.

## Étape 1 : vitesse (seuil : 3 fois QuickJS) — atteinte
Banc `bench/moteur-js` : fonctions de React 19 extraites mot pour mot (création, réconciliation, comparaison, remontée), plus un pilote.
1 000 lignes, médiane de 7 passages, tous **sans JIT**. Totaux et empreintes identiques partout.

| | Notre moteur | QuickJS | V8 12.4 | JavaScriptCore 2.52 | SpiderMonkey 162 |
|---|--:|--:|--:|--:|--:|
| Montage (ms) | 6,9 | 32,7 | 11,1 | 18,7 | 14,9 |
| Tout modifier (ms) | **6,4** | 28,0 | 7,3 | 14,4 | 14,9 |
| Une ligne (ms) | **1,5** | 6,5 | 1,6 | 3,2 | 2,4 |
| Inverser (ms) | **1,7** | 6,6 | 1,9 | 4,4 | 2,5 |
| RAM totale (Mo) | **5,8** | 10,4 | 75 (Node compris) | 25 | 48 |

## Étape 0 : reprise (seuil : 10 ms) — atteinte
| Lignes | Image | Sauvegarde | Chargement, contrôle compris |
|--:|--:|--:|--:|
| 1 000 | 1,6 Mo | 2,7 ms | 0,7 ms |
| 9 000 | 14 Mo | 27 ms | 3,6 ms (12 ms disque froid) |

La suite du programme dans un autre processus est identique ; ASLR actif ; 8 fichiers abîmés sur 8 refusés.

## Budget de 15 Mo pour le vrai React
**Estimation, pas une mesure** : le vrai React ne tourne pas encore.
- Objets de l'appli React 18 de 1 000 lignes relevés dans V8 et convertis dans notre format : 2,8 Mo. Le même calcul surévalue de 15 % le banc connu.
- React 19 compilé en entier : 0,6 Mo. 5 fonctions refusées, toutes pour une expression régulière.
- Total attendu : environ 8 Mo pour le moteur seul.

## Justesse
Environ 5 500 programmes aléatoires sans écart avec Node sur les dernières versions, chacun aussi sous torture du ramasse-miettes.
Bugs trouvés ainsi et corrigés : clés perdues au ramassage après `delete`, `0 === -0`, clé supprimée pendant `for…in`, `let` lu trop tôt.

## Limites
- Un seul banc, fait de fonctions de React sans hooks, sans effets et sans DOM. Il ne dit rien d'autres styles de code (calcul flottant, textes, regex).
- Le moteur est incomplet : ajouter le reste du langage peut le ralentir et l'alourdir.
- V8 et JavaScriptCore avec JIT restent plus rapides sur du code répété.

# Suite : langage et branchement dans C (29 décembre 2026)
Les sections ci-dessus décrivent l'état d'avant.
- **Langage** : test262, 85,6 % sur un échantillon d'un test sur 12 (2 654 sur 3 100, 314 hors sujet écartés), sans plantage.
- **Vraies applis** : React 18, React 19, Vue 3 et Svelte 5 non modifiés donnent le même contenu que Chromium après chaque clic. 18 pages de test sur 18.
- **Repli** : si une page demande ce que le moteur n'a pas (`BigInt`, `Intl`, WebAssembly…), elle est relancée avec QuickJS ou JavaScriptCore.
- **Fonctions du DOM en Rust** (`crates/pont`), y compris `element.style`.
- **Démarrage** : la bibliothèque et le DOM sont préparés à la compilation du programme et embarqués (292 Ko). 3,7 ms → 0,3 ms.
- **Reprise** : la mémoire des scripts est gardée à côté de la page. Pas de reprise si la page a lu la date : ses scripts sont relancés.
- **Code compilé gardé** (`depot.rs`) : les scripts de plus de 16 Ko déjà vus ailleurs ne sont pas recompilés. Ouverture : −3 à −10 ms selon la bibliothèque.
- **Budget de 15 Mo : tenu**, 6 à 7 Mo ajoutés par la page de 1 000 lignes.

Fusionner des instructions n'a rapporté que 1 à 2 % : l'interpréteur approche de sa limite. Aller nettement plus vite demanderait un JIT.

Limites : les 53 fonctions du navigateur qui manquaient (réseau, canvas, `getComputedStyle`…) manquent toujours. Le code compte beaucoup de `unsafe` :
ne pas exécuter de script inconnu.
