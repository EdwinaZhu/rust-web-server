use std::io::BufReader;
use std::net::{TcpListener, TcpStream};
use std::io::prelude::*;
use multhrd_server::ThreadPool;

fn main() {
    println!("Hello, world!");
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    let tp = ThreadPool::new(4);
    let mut task_cnt = 0;
    for stream in listener.incoming() {
        task_cnt += 1;
        if task_cnt > 2 {
            println!("Shutting down server.");
            drop(tp);
            break;
        }
        let stream = stream.unwrap();
        tp.execute(move ||handle_connection(stream));
    }
    // for stream in listener.incoming() {
    //     let stream = stream.unwrap();
    //     handle_connection(stream);
    // }    
}

fn handle_connection(mut stream: TcpStream) {
    // Handle the connection
    let bufreader = BufReader::new(&mut stream);
    let line: Vec<_> = bufreader
    .lines()
    .map(|result| result.unwrap())
    .take_while(|line| !line.is_empty())
    .collect();
    println!("Request: {:#?}", line);

    let response = "HTTP/1.1 200 OK\r\n\r\n".as_bytes();
    let _ = stream.write_all(response);
}
