use x37_1_display_and_default::ServerConfig;

#[test]
fn default_provides_localhost_8080_and_supports_update_syntax() {
    let cfg = ServerConfig::default();
    assert_eq!(cfg.host, "127.0.0.1");
    assert_eq!(cfg.port, 8080);

    let custom = ServerConfig {
        port: 3000,
        ..ServerConfig::default()
    };
    assert_eq!(custom.host, "127.0.0.1");
    assert_eq!(custom.port, 3000);
}

#[test]
fn display_formats_host_colon_port_and_enables_to_string() {
    let cfg = ServerConfig::default();
    assert_eq!(format!("{cfg}"), "127.0.0.1:8080");
    assert_eq!(cfg.to_string(), "127.0.0.1:8080");

    let custom = ServerConfig {
        host: String::from("0.0.0.0"),
        port: 443,
    };
    assert_eq!(custom.to_string(), "0.0.0.0:443");
}
