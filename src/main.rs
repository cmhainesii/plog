
use serde::Serialize;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug)]
#[serde(default)]
struct LogEntry {
    id: Uuid,
    airline: String,
    flight_number: String,
    departure_airport: String,
    arrival_airport:String,
    cruise_altitude: u32,
    air_hours: u32,
    fuel_lbs: u32,
    

}

impl Default for LogEntry {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            airline: String::new(),
            flight_number: String::new(),
            departure_airport: String::new(),
            arrival_airport: String::new(),
            cruise_altitude: 0,
            air_hours: 0,
            fuel_lbs: 0,
        }
    }
}


fn main() -> Result<(), Box<dyn std::error::Error>> {

    let mut trips = Vec::new();

 
    let my_entry = LogEntry {
        id: Uuid::new_v4(),
        airline: String::from("989"),
        flight_number: String::from("989"),
        departure_airport: String::from("KPHL"),
        arrival_airport: String::from("KBOS"),
        cruise_altitude: 33000,
        air_hours: 1,
        fuel_lbs: 12_667,
    };

    trips.push(my_entry);

    let my_entry = LogEntry {
        id: Uuid::new_v4(),
        airline: String::from("989"),
        flight_number: String::from("989"),
        departure_airport: String::from("KPHL"),
        arrival_airport: String::from("KBOS"),
        cruise_altitude: 33000,
        air_hours: 1,
        fuel_lbs: 12_667,
    };

    trips.push(my_entry);

    let mut json = serde_json::to_string_pretty(&trips)?;
    json.push('\n');
    println!("{json}");

    std::fs::write("pilot.log", json)?;

    Ok(())

    



}
