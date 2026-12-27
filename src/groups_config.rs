
use std::collections::{HashMap, HashSet};
use crate::ansible_config::parse_ini_inventories;
use crate::hostctl_config::parse_hostctl_config;
use std::ffi::OsStr;
use clap_complete::engine::CompletionCandidate;
use crate::parameters::has_nodes_flag;

pub fn dump_batch_list(items: Vec<String>) {
    let sorted_vec = unified_node_list(items);
    println!("{}", sorted_vec.join(" "));
}

pub fn unified_node_list(items: Vec<String>) -> Vec<String> {
    let groups_map = get_groups_and_nodes(items);

    let mut unified_set: HashSet<String> = HashSet::new();
    for (_, nodes) in groups_map.iter() {
        for node in nodes {
            unified_set.insert(node.to_string());
        }
    }
    let mut sorted_vec: Vec<String> = unified_set.iter().cloned().collect();
    sorted_vec.sort();
    sorted_vec
}

pub fn get_groups_and_nodes(items: Vec<String>) -> HashMap<String, Vec<String>> {
    let mut select_all = false;
    if items.contains(&"all".to_string()) || items.len() == 0 {
        select_all = true;
    }
    let mut groups: HashMap<String,Vec<String>> = std::collections::HashMap::new();

    groups = parse_hostctl_config(groups, &items, select_all);
    groups = parse_ini_inventories(groups, items, select_all).unwrap_or_else(|err| {
        eprintln!("Error while reading the ansible inventories: {err}");
        std::process::exit(1);
    });
    groups
}


pub fn dump_groups(items: Vec<String>, json: bool, quiet: bool) {
    let groups_map = get_groups_and_nodes(items);
    let empty: Vec<String> = Vec::new();
    if json {
        let json_string = serde_json::to_string_pretty(&groups_map).unwrap();
        println!("{}", json_string);
    } else {

        let mut sorted_group_names: Vec<&String> = groups_map.keys().collect();
        sorted_group_names.sort();

        for group_name in sorted_group_names {
            if quiet {
                println!("{}", group_name);
            }else {
                println!("{}: {}", group_name, groups_map.get(group_name).unwrap_or(&empty).join(", "));
            }
        }
    }
}

pub fn complete_items(current: &OsStr) -> Vec<CompletionCandidate> {
    let Some(prefix) = current.to_str() else {
        return Vec::new();
    };

    let groups_map = get_groups_and_nodes(Vec::new());
    if has_nodes_flag() {
        let set: HashSet<String> = groups_map
            .values()
            .flat_map(|items| items.iter().cloned())
            .collect();
        set.into_iter()
            .filter(|name| name.starts_with(prefix))
            .map(CompletionCandidate::new)
            .collect()
    } else {
        let mut candidates: Vec<&String> = groups_map.keys().collect();
        candidates.sort();
        candidates
            .into_iter()
            .filter(|name| name.starts_with(prefix))
            .map(CompletionCandidate::new)
            .collect()
        }
}

