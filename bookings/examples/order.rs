//! В каком порядке HashMap и BTreeMap отдают ключи.

use std::collections::{BTreeMap, HashMap};

fn main() {
    let names = ["Анна", "Борис", "Вера", "Глеб", "Дина"];
    let hash: HashMap<&str, usize> = names.iter().map(|n| (*n, n.len())).collect();
    let tree: BTreeMap<&str, usize> = names.iter().map(|n| (*n, n.len())).collect();
    println!("HashMap:  {:?}", hash.keys().collect::<Vec<_>>());
    println!("BTreeMap: {:?}", tree.keys().collect::<Vec<_>>());
}
