fn main() {
    let max_connections: u32 = 100;
    let mode: char = 'P';

    println!("До теста: лимит={max_connections}, режим={mode}");

    {
        let max_connections = max_connections * 3;
        let mode = 'T';
        println!("Во время теста: лимит={max_connections}, режим={mode}");
    }

    println!("После теста: лимит={max_connections}, режим={mode}");
}
