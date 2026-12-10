use day2::{ WAY, INPUT };

fn main() -> Result<(), &'static str> {
    let mut distance = 0;
    let mut waypoints = WAY.chars().cycle();

    // current position
    let _ = match waypoints.next() {
        Some(_) => (),
        None => return Err("Unknown current waypoint")
    };

    for i in INPUT.chars() {
        let index = match waypoints.position(|w| w == i) {
            Some(num) => num,
            None => return Err("Unknown index")
        };
        distance += index + 1;
    }

    println!("Result for part 1: {distance}");

    let mut way = WAY.chars();
    let _ = match way.next() {
        Some(_) => (),
        None => return Err("Can't iterate the WAY"),
    };

    distance = INPUT.len() * 6 - way.position(|c| INPUT.contains(c)).map_or(0, |i| 5 - i);

    println!("Result for part 2: {distance}");
    Ok(())
}
