
use std::collections::{HashMap, HashSet};
use crate::ansible_config::parse_ini_inventories;
use crate::hostctl_config::parse_hostctl_config;

pub fn dump_batch_list(mut items: Vec<String>) {
    if items.len() == 0 {
        items.push("all".to_string());
    }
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

pub fn dump_groups_for_completion() {
    let groups_map = get_groups_and_nodes(vec!["all".to_string()]);
    let groups: Vec<String> = groups_map.keys().cloned().collect();
    println!("{}", groups.join(" "));
}

pub fn get_groups_and_nodes(items: Vec<String>) -> HashMap<String, Vec<String>> {
    let mut select_all = false;
    if items.contains(&"all".to_string()) {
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


pub fn dump_groups(mut items: Vec<String>, json: bool, quiet: bool) {
    if items.len() == 0 {
        items.push("all".to_string());
    }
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


