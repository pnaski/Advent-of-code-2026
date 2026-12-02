pub mod days;

pub enum SolutionPart {
    Part1,
    Part2,
}

pub fn import_input(day: u32) -> Result<String, &'static str> {
    if day > 12 {
        return Err("Day outside of 0-12 range");
    }
    let url = format!("https://adventofcode.com/2026/day/{}/input", day);
    dotenvy::dotenv().unwrap();
    let session = std::env::var("AOC_SESSION").unwrap();
    let response = reqwest::blocking::Client
        ::new()
        .get(&url)
        .header(reqwest::header::COOKIE, format!("session={session}"))
        .send()
        .unwrap()
        .error_for_status()
        .unwrap();

    let input = response.text().unwrap();

    return Ok(input);
}
