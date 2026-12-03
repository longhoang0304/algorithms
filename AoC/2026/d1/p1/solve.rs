use std::io;
use std::collections::HashMap;

fn main() {
    let mut buffer = String::new();
    let mut result = 1;
    let mut counter: HashMap<u32, u32> = HashMap::new();

    loop {
        io::stdin().read_line(&mut buffer).expect("Failed to read line");
        if buffer == "\n" || buffer == "\r\n" || buffer.len() == 0 {
            break;
        }
        let b = buffer.clone();
        let sb = b.trim();

        buffer.clear();
        *counter.entry(sb.parse().unwrap()).or_insert(0) += 1;
    }

    let mut entries: Vec<_> = counter.into_iter().collect();
    
    entries.sort_by(|a, b| b.1.cmp(&a.1));

    let top_three = entries.iter().take(3);

    for e in top_three {
        result *= &e.0;
    }

    println!("{}", result);
}
