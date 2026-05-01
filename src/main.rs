use std::io::{self, Write, BufRead, BufReader, Read};
use std::net::TcpStream;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut stream = TcpStream::connect("127.0.0.1:6379")?;
    let mut reader = BufReader::new(stream.try_clone()?);

    println!("Connected to server");

    loop {
        print!("> ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let input = input.trim();

        if input.is_empty() {
            continue;
        }

        if input == "exit" {
            break;
        }

        let resp = encode_resp(input);
        stream.write_all(resp.as_bytes())?;

        read_response(&mut reader)?;
    }

    Ok(())
}

fn encode_resp(input: &str) -> String {
    let parts: Vec<&str> = input.split_whitespace().collect();

    let mut result = format!("*{}\r\n", parts.len());

    for part in parts {
        result.push_str(&format!("${}\r\n{}\r\n", part.len(), part));
    }

    result
}

// 🔥 CORRECT RESP PARSER
fn read_response(reader: &mut BufReader<TcpStream>) -> Result<(), Box<dyn std::error::Error>> {
    let mut prefix = [0; 1];
    reader.read_exact(&mut prefix)?;

    match prefix[0] {
        b'+' => {
            let mut line = String::new();
            reader.read_line(&mut line)?;
            println!("{}", line.trim());
        }

        b'-' => {
            let mut line = String::new();
            reader.read_line(&mut line)?;
            println!("(error) {}", line.trim());
        }

        b'$' => {
            let mut len_line = String::new();
            reader.read_line(&mut len_line)?;

            let len: i64 = len_line.trim().parse()?;

            if len == -1 {
                println!("(nil)");
                return Ok(());
            }

            let mut buffer = vec![0; len as usize];
            reader.read_exact(&mut buffer)?;

            let mut crlf = [0; 2];
            reader.read_exact(&mut crlf)?;

            println!("{}", String::from_utf8_lossy(&buffer));
        }

        b':' => {
            let mut line = String::new();
            reader.read_line(&mut line)?;
            println!("{}", line.trim());
        }

        _ => {
            println!("Unknown response");
        }
    }

    Ok(())
}