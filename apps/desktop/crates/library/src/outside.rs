//! What someone enters elsewhere so that the server can be reached from outside the home.

const EXAMPLE_DOMAIN: &str = "media.example.com";

/// `media.example.com` out of whatever was typed or pasted.
pub fn domain_of(typed: &str) -> String {
    let typed = typed.trim().to_lowercase();
    let without_scheme = typed
        .strip_prefix("https://")
        .or_else(|| typed.strip_prefix("http://"))
        .unwrap_or(&typed);
    let end = without_scheme
        .find(['/', '?', '#'])
        .unwrap_or(without_scheme.len());
    without_scheme[..end].to_owned()
}

/// The name of the DNS record for a domain: `media` for `media.example.com`.
pub fn record_name(domain: &str) -> &str {
    let parts: Vec<_> = domain.split('.').collect();
    if parts.len() > 2 { parts[0] } else { "media" }
}

pub fn caddy_file(domain: &str, target: &str) -> String {
    let domain = or_example(domain);
    format!("{domain} {{\n\treverse_proxy {target}\n}}")
}

pub fn nginx_site(domain: &str, target: &str) -> String {
    let domain = or_example(domain);
    format!(
        "server {{
    listen 80;
    server_name {domain};

    location / {{
        proxy_pass http://{target};
        proxy_set_header Host $host;
        proxy_set_header X-Forwarded-Proto $scheme;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_buffering off;
    }}
}}"
    )
}

/// The command that gets Nginx its certificate.
pub fn certbot_command(domain: &str) -> String {
    format!("certbot --nginx -d {}", or_example(domain))
}

fn or_example(domain: &str) -> &str {
    if domain.is_empty() {
        EXAMPLE_DOMAIN
    } else {
        domain
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_domain_in_what_was_pasted() {
        assert_eq!(
            domain_of(" https://Media.Example.com/halo?a=1 "),
            "media.example.com"
        );
        assert_eq!(domain_of("media.example.com"), "media.example.com");
        assert_eq!(domain_of("  "), "");
    }

    #[test]
    fn names_the_dns_record() {
        assert_eq!(record_name("films.example.com"), "films");
        assert_eq!(record_name("example.com"), "media");
        assert_eq!(record_name(""), "media");
    }

    #[test]
    fn writes_the_domain_and_target_into_the_configuration() {
        let caddy = caddy_file("media.home.com", "localhost:4810");
        assert_eq!(caddy, "media.home.com {\n\treverse_proxy localhost:4810\n}");
        let nginx = nginx_site("", "192.168.1.20:4810");
        assert!(nginx.contains("server_name media.example.com;"));
        assert!(nginx.contains("proxy_pass http://192.168.1.20:4810;"));
    }
}
