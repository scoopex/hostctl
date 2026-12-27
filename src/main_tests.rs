use crate::parameters::has_nodes_flag_from;

#[test]
fn reads_nodes_flag_with_clap() {
    assert!(has_nodes_flag_from(
        ["hostctl", "--nodes", "--command", "uptime"],
        false
    ));
    assert!(!has_nodes_flag_from(
        ["hostctl", "--command", "uptime"],
        false
    ));
    assert!(has_nodes_flag_from(
        [
            "/usr/bin/hostctl",
            "--",
            "hostctl",
            "-c",
            "uptime",
            "-n",
            "",
        ],
        true
    ));
    assert!(!has_nodes_flag_from(
        ["/usr/bin/hostctl", "--", "--nodes"],
        true
    ));
    assert!(!has_nodes_flag_from(
        ["hostctl", "--", "hostctl", "-n"],
        false
    ));
}
