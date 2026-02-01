use cloudflare::{
    endpoints::dns::dns::{DnsContent, UpdateDnsRecord, UpdateDnsRecordParams},
    framework::{
        auth::Credentials,
        client::{ClientConfig, blocking_api::HttpApiClient},
        response::ApiFailure,
    },
};
use std::{env, error::Error, thread::sleep, time::Duration};

fn main() -> Result<(), Box<dyn Error>> {
    dotenvy::dotenv()?;
    let mut token = String::new();
    let mut zone_id = String::new();
    let mut record_id = String::new();

    for (key, val) in env::vars() {
        if key == "CLOUDFLARE_API_TOKEN" {
            token = val.clone();
        }
        if key == "CLOUDFLARE_ZONE_ID" {
            zone_id = val.clone();
        }
        if key == "CLOUDFLARE_RECORD_ID" {
            record_id = val.clone();
        }
    }

    if token == String::new() {
        panic!("could not find CLOUDFLARE_API_TOKEN in .env");
    }
    if zone_id == String::new() {
        panic!("could not find CLOUDFLARE_API_TOKEN in .env");
    }
    if record_id == String::new() {
        panic!("could not find CLOUDFLARE_API_TOKEN in .env");
    }

    let credentials = Credentials::UserAuthToken { token };

    let api_client = HttpApiClient::new(
        credentials,
        ClientConfig::default(),
        cloudflare::framework::Environment::Production,
    )?;

    let mut response;

    loop {
        let ip_raw = reqwest::blocking::get("http://checkip.amazonaws.com/")?.text()?;
        let ip = ip_raw.as_str().trim();

        let endpoint = UpdateDnsRecord {
            zone_identifier: &zone_id,
            identifier: &record_id,
            params: UpdateDnsRecordParams {
                ttl: Some(1),
                proxied: Some(true),
                name: "zerodev.sh",
                content: DnsContent::A {
                    content: ip.parse().expect("failed to parse IP address"),
                },
            },
        };

        response = api_client.request(&endpoint);

        // print the response
        match response {
            Ok(success) => {
                println!("Success: {:#?}", success);
            }
            Err(error) => match error {
                ApiFailure::Error(status, errors) => {
                    println!("HTTP {}:", status);
                    for e in errors.errors {
                        println!("Error: {}: {}", e.code, e.message);
                        for (k, v) in e.other {
                            println!("{}: {}", k, v);
                        }
                    }
                    for (k, v) in &errors.other {
                        println!("{}: {}", k, v);
                    }
                }
                ApiFailure::Invalid(error) => println!("Error: {}", error),
            },
        }

        sleep(Duration::new(300, 0));
    }
}
