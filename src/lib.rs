//! Moteur JavaScript expérimental : interpréteur sans JIT, dont **toute** la mémoire vit dans une
//! réserve à références relatives de 32 bits. Voir README.md pour ce qui est couvert.
pub mod tas;
pub mod vues;
pub mod code;
mod annexe;
mod temporal;
pub mod fuseaux;
pub mod compile;
pub mod vm;
pub mod dates;
pub mod natif;
pub mod objets;
pub mod promesse;
pub mod texte;
pub mod image;
pub mod depot;
pub mod partage;
mod agents;
pub mod grand;
pub mod modules;
