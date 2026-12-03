use std::io;

fn main() {
    let mut buffer = String::new();
    let mut result = 0;
    loop {
        io::stdin().read_line(&mut buffer).expect("Failed to read line");
        if buffer == "\n" || buffer == "\r\n" || buffer.len() == 0 {
            break;
        }
        let b = buffer.clone();
        let striped_buffer = b.trim();

        buffer.clear();
        // TODO
    }

    println!("{}", result);
}
