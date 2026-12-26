use csv;
use std::error::Error;
fn main() {
    if let Err(e) = read_from_file("./customers.csv") {
        eprintln!("Error reading from file: {}", e);
    }
}

fn read_from_file(path: &str) -> Result<(), Box<dyn Error>> {
    let mut rdr = csv::Reader::from_path(path)?;
    let headers = rdr.headers()?;
    println!("Headers: {:?}", headers);
    for result in rdr.records() {
        let record = result?;
        println!("{:?}", record);
    }
    Ok(())
}
