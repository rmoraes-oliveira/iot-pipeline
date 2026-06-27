use rumqttc::{AsyncClient, MqttOptions, QoS, Event, Packet};
use influxdb2::{Client, models::DataPoint};
use std::env;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let mqtt_host = env::var("MQTT_HOST").unwrap_or_else(|_| "localhost".to_string());
    let mqtt_port: u16 = env::var("MQTT_PORT").ok().and_then(|v| v.parse().ok()).unwrap_or(1883);
    let mqtt_username = env::var("MQTT_USERNAME").ok();
    let mqtt_password = env::var("MQTT_PASSWORD").ok();
    let influx_url = env::var("INFLUX_URL").expect("INFLUX_URL must be set");
    let influx_token = env::var("INFLUX_TOKEN").expect("INFLUX_TOKEN must be set");
    let influx_org = env::var("INFLUX_ORG").expect("INFLUX_ORG must be set");
    let influx_bucket = env::var("INFLUX_BUCKET").expect("INFLUX_BUCKET must be set");

    println!("Starting MQTT subscriber...");

    let influx_client = Client::new(&influx_url, &influx_org, &influx_token);
    let mut mqttoptions = MqttOptions::new("subscriber", &mqtt_host, mqtt_port);
    mqttoptions.set_keep_alive(std::time::Duration::from_secs(30));
    if let (Some(user), Some(pass)) = (mqtt_username, mqtt_password) {
        mqttoptions.set_credentials(user, pass);
    }

    let (client, mut eventloop) = AsyncClient::new(mqttoptions, 100);
    client.subscribe("sensors/#", QoS::AtMostOnce).await.unwrap();

    loop {
        let event = eventloop.poll().await;
        match event {
            Ok(Event::Incoming(Packet::Publish(publish))) => {
                let payload_str = String::from_utf8_lossy(&publish.payload);
                let topic = &publish.topic;
                println!("Received message on topic '{}': {}", topic, payload_str);

                let parts: Vec<&str> = topic.split('/').collect();
                let client_id = parts.get(1).cloned().unwrap_or("<unknown>");
                let measurement = parts.get(2).cloned().unwrap_or("<unknown>");

                if let Ok(json_payload) = serde_json::from_str::<serde_json::Value>(&payload_str) {
                    let value = json_payload[measurement]
                        .as_f64()
                        .or_else(|| json_payload["value"].as_f64());

                    let Some(value) = value else {
                        eprintln!("No numeric value found in payload: {}", payload_str);
                        continue;
                    };

                    let point = DataPoint::builder("sensor-reading")
                        .tag("client_id", client_id)
                        .tag("measurement", measurement)
                        .field("value", value)
                        .build()
                        .unwrap();

                    // ponytail: unwrap_or(0.0) silently drops bad payloads — add validation if data quality matters
                    match influx_client.write(&influx_bucket, futures::stream::iter([point])).await {
                        Ok(_) => println!("Data written to InfluxDB successfully."),
                        Err(e) => eprintln!("Failed to write data to InfluxDB: {}", e),
                    }
                } else {
                    eprintln!("Failed to parse JSON payload: {}", payload_str);
                }
            }
            Ok(_) => {}
            Err(e) => eprintln!("Error in MQTT event loop: {}", e),
        }
    }
}
