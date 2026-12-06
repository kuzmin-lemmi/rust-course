use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let max_connections: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let mode: char = input.trim().parse().unwrap();

    println!("До теста: лимит={max_connections}, режим={mode}");

    {
        let max_connections = max_connections * 3;
        let mode = 'T';
        println!("Во время теста: лимит={max_connections}, режим={mode}");
    }

    println!("После теста: лимит={max_connections}, режим={mode}");
}
