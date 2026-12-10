// use day3::INPUT;

const INPUT: &str = "#####
#####
#####
#####
#####";

fn main() {
    let mut dots = 0;
    let mut counter = 0;
    let mut squares = 0;

    'sas: for i in INPUT.lines() {
        for j in i.chars() {
            if j == '#' { counter += 1 }

            if (counter == 1
            || counter == 3)
            && i.contains('.')
            { dots += 1 }

            if counter == 2 || counter == 4 {
                if counter == 4 { squares += 1 }
                for _ in 0..dots {
                    continue 'sas
                }
            }
        }
        counter = 0;
    }

    println!("dots: {dots}");
    println!("counter: {counter}");
    println!("squares: {squares}");
}
