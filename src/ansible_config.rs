use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::{env, fs};
use std::sync::OnceLock;
use regex::Regex;

#[derive(Default)]
struct IniGroup {
    direct_hosts: BTreeSet<String>,
    children: BTreeSet<String>,
}

enum SectionKind {
    Hosts(String),
    Children(String),
    Ignore,
}


fn prefix_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[A-Za-z0-9_-]+$").expect("valid regex"))
}

fn parse_path_mapping(path_mapping: &str) -> Result<(&str, &str), String> {
    let (path, prefix) = path_mapping
        .split_once(':')
        .ok_or_else(|| format!("Missing the colon: '{path_mapping}'"))?;

    if !prefix_regex().is_match(prefix) {
        return Err(format!(
            "Invalid prefix '{prefix}' in '{path_mapping}': only alphanumeric characters, '-' and '_' are allowed."
        ));
    }
    Ok((path, prefix))
}

pub fn parse_ini_inventories(mut groups: HashMap<String, Vec<String>>, items: Vec<String>, select_all: bool) -> Result<HashMap<String, Vec<String>>, Box<dyn std::error::Error>> {
    let raw = match env::var("HOSTCTL_ANSIBLE_INVENTORIES") {
        Ok(val) => val,
        Err(env::VarError::NotPresent) => return Ok(groups),
        Err(err) => return Err(err.into()),
    };
    let files: Vec<String> = raw
        .split(',')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(ToOwned::to_owned)
        .collect();

    for path_mapping in files.iter() {
        let (path, prefix) = parse_path_mapping(path_mapping)?;
        let groups_iter = parse_ini_inventory(path, prefix)
            .map_err(|err| format!("Error in '{path}': {err}"))?;

        for (group, hosts) in groups_iter {
            if items.contains(&group) || select_all {
                groups.entry(group).or_default().extend(hosts);
            }
        }
    }
    Ok(groups)
}

pub fn parse_ini_inventory(path: &str, prefix: &str) -> Result<BTreeMap<String, BTreeSet<String>>, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?;
    let mut raw_groups: BTreeMap<String, IniGroup> = BTreeMap::new();
    let mut ungrouped = BTreeSet::new();
    let mut section = SectionKind::Ignore;

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }

        if line.starts_with('[') && line.ends_with(']') {
            let header = &line[1..line.len() - 1];
            if let Some((grp, modifier)) = header.split_once(':') {
                match modifier {
                    "children" => {
                        raw_groups.entry(grp.to_string()).or_default();
                        section = SectionKind::Children(grp.to_string());
                    }
                    _ => section = SectionKind::Ignore, // z. B. :vars
                }
            } else {
                raw_groups.entry(header.to_string()).or_default();
                section = SectionKind::Hosts(header.to_string());
            }
            continue;
        }

        match &section {
            SectionKind::Ignore => {
                // hosts in front of the first section are in "ungrouped"
                if let Some(host) = line.split_whitespace().next() {
                    ungrouped.insert(host.to_string());
                }
            }
            SectionKind::Hosts(group_name) => {
                // First token is hostname, remaining key=value pairs are host-variables
                if let Some(host) = line.split_whitespace().next() {
                    raw_groups
                        .entry(group_name.clone())
                        .or_default()
                        .direct_hosts
                        .insert(host.to_string());
                }
            }
            SectionKind::Children(parent_group) => {
                if let Some(child_name) = line.split_whitespace().next() {
                    raw_groups
                        .entry(child_name.to_string())
                        .or_default();
                    raw_groups
                        .entry(parent_group.clone())
                        .or_default()
                        .children
                        .insert(child_name.to_string());
                }
            }
        }
    }

    let mut resolved: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for group_name in raw_groups.keys() {
        let mut hosts = BTreeSet::new();
        let mut stack = vec![group_name.clone()];
        let mut visited = BTreeSet::new();

        while let Some(curr) = stack.pop() {
            if !visited.insert(curr.clone()) {
                continue;
            }
            if let Some(grp) = raw_groups.get(&curr) {
                hosts.extend(grp.direct_hosts.iter().cloned());
                stack.extend(grp.children.iter().cloned());
            }
        }
        let group_name_with_prefix = format!("{prefix}_{group_name}");
        resolved.insert(group_name_with_prefix, hosts);
    }

    if !ungrouped.is_empty() {
        resolved.insert(format!("{prefix}_ungrouped").to_string(), ungrouped);
    }
    Ok(resolved)
}
