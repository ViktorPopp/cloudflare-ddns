use cloudflare::{
    endpoints::{
        dns::dns::{
            DnsContent, DnsRecord, ListDnsRecords, ListDnsRecordsOrder, ListDnsRecordsParams,
            UpdateDnsRecord, UpdateDnsRecordParams,
        },
        zones::zone::{ListZones, ListZonesOrder, ListZonesParams, Zone},
    },
    framework::{
        OrderDirection,
        auth::Credentials,
        client::{ClientConfig, blocking_api::HttpApiClient},
    },
};
use std::{env, error::Error, net::Ipv4Addr, thread::sleep, time::Duration};

fn list_zones(api_client: &HttpApiClient) -> Vec<Zone> {
    let endpoint = ListZones {
        params: ListZonesParams {
            name: None,
            status: None,
            page: None,
            per_page: Some(50), // TODO: We only support up to 50 Zones
            order: Some(ListZonesOrder::Name),
            direction: Some(OrderDirection::Ascending),
            search_match: None,
        },
    };

    let response = api_client.request(&endpoint);

    match response {
        Ok(success) => success.result,
        Err(error) => panic!("failed to list zones: {:#?}", error),
    }
}

fn list_dns_records(api_client: &HttpApiClient, id: &str) -> Vec<DnsRecord> {
    let endpoint = ListDnsRecords {
        zone_identifier: id,
        params: ListDnsRecordsParams {
            record_type: None,
            name: None,
            page: None,
            per_page: Some(500), // I really hope people don't have more than that
            order: Some(ListDnsRecordsOrder::Name),
            direction: Some(OrderDirection::Ascending),
            search_match: None,
        },
    };

    let response = api_client.request(&endpoint);

    match response {
        Ok(success) => success.result,
        Err(error) => panic!("failed to list DNS records from {}: {:#?}", id, error),
    }
}

fn set_record_ip(
    api_client: &HttpApiClient,
    zone_id: &String,
    record_id: &String,
    record_name: &str,
    ip: &Ipv4Addr,
) {
    let endpoint = UpdateDnsRecord {
        zone_identifier: &zone_id,
        identifier: &record_id,
        params: UpdateDnsRecordParams {
            ttl: None,
            proxied: Some(true),
            name: record_name,
            content: DnsContent::A { content: *ip },
        },
    };

    let response = api_client.request(&endpoint);

    match response {
        Ok(success) => {}
        Err(error) => panic!("failed to overwrite DNS record"),
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    dotenvy::dotenv()?;
    let mut token = String::new();
    let mut domains = String::new();

    for (key, val) in env::vars() {
        if key == "CLOUDFLARE_API_TOKEN" {
            token = val.clone();
        }
        if key == "DOMAINS" {
            domains = val.clone();
        }
    }

    if token == String::new() {
        panic!("could not find CLOUDFLARE_API_TOKEN in .env");
    }

    if domains == String::new() {
        panic!("could not find DOMAINS in current environment");
    }
    let domains: Vec<&str> = domains.split(',').collect();
    println!("{:#?}", domains);

    let credentials = Credentials::UserAuthToken { token };

    let api_client = HttpApiClient::new(
        credentials,
        ClientConfig::default(),
        cloudflare::framework::Environment::Production,
    )?;

    loop {
        let ip_raw = reqwest::blocking::get("http://checkip.amazonaws.com/")?.text()?;
        let ip: Ipv4Addr = ip_raw
            .as_str()
            .trim()
            .parse()
            .expect("faile to parse IP address");

        let zones = list_zones(&api_client);
        for zone in zones {
            let records = list_dns_records(&api_client, &zone.id);
            for record in records {
                if domains.contains(&record.name.as_str()) {
                    set_record_ip(&api_client, &zone.id, &record.id, &record.name, &ip);
                }
            }
        }

        sleep(Duration::new(300, 0));
    }
}
