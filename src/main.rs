// Filename: main.rs
// Info: Minimal backend http server.  Very hacked together, not an expert rustacean (yet)
use std::fs;
use std::net::SocketAddr;
use std::ops::Sub;
use std::time::{SystemTime, SystemTimeError, UNIX_EPOCH};

use chrono::Utc;
use hyper::body::{Incoming};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request};
use hyper_util::rt::TokioIo;
use tokio::net::TcpListener;
use rand::{RngCore, SeedableRng};
use rand::rngs::SmallRng;

use crate::wordle::WordleGame;

mod wordle;


fn load_wordlist(path: &str) -> Result<Vec<String>, std::io::Error> {
    let words = fs::read_to_string(path)?
        .split('\n')
        // stupid intermediate to_string call to keep borrow checker happy that probably kills my performance
        .map(|x| x.to_string())
        .collect();
    Ok(words)
}

/*
    Deterministic word selection.

    This should ensure even if our wordle web server restarts, we still select the correct word for that day.

    To change the word of the day, we simply schedule a service restart after the day change.

    We also implement a check that prevents us from selecting the same word on back-to-back days.
*/
fn pick_word(wordlist: &Vec<String>) -> Result<&str, SystemTimeError>{

    const DAY_SECS: u64 = 86400;

    let seed = SystemTime::now().duration_since(UNIX_EPOCH)?;
    let (day, _overflowed) = seed.as_secs().overflowing_div(DAY_SECS);
    let word_idx = SmallRng::seed_from_u64(day).next_u64() as usize % wordlist.len();

    // let's make sure we don't have the same word on back-to-back days
    let (prior_day, _overflowed) = seed.as_secs().sub(DAY_SECS).overflowing_div(DAY_SECS);
    let prior_word_idx = SmallRng::seed_from_u64(prior_day).next_u64() as usize % wordlist.len();

    if prior_word_idx == word_idx {
        /*
            We then will use the utc calendar day as the offset to pick our number.
            This means even if we have a (unlikely) run of 3 or more identical indices: (3, 3, 3, ...)
            We still won't pick the same index, and therefore, have unique words each day!
        */
        let now_utc = Utc::now();
        let day_of_month = chrono::Datelike::day(&now_utc) as usize;
        let fixed_idx = (word_idx + day_of_month) % wordlist.len();
        return Ok(&wordlist[fixed_idx])
    }

    Ok(&wordlist[word_idx])
}


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {

    println!("[*] Loading wordlist...");

    // load our wordlist
    let words = load_wordlist("WORDS").expect("[x] Could not read wordlist from WORDS file.");
    // pick our word
    let word_of_the_day = pick_word(&words).expect("[x] Encountered unexpected error with system RNG");

    /*
     I believe the Async-OpenAI Client wraps around reqwest::Client which itself uses Arc internally 
     so I think the ".clone()"s should still reference the main connection pool instance.
     otherwise, not really feeling like engineering out a whole mutex setup for this that isn't going to give me brain bleed. 
    */
    let openai_client = async_openai::Client::new();

    // let's check that we have the API key available
    std::env::var("OPENAI_API_KEY").expect("[x] environment variable OPENAI_API_KEY does not exist");

    // by default the API key is an environmental variable stored in OPENAI_API_KEY
    let game = WordleGame::new(word_of_the_day.to_string(), openai_client.clone());

    const PORT: u16 = 3000;
    let addr = SocketAddr::from(([127, 0, 0, 1], PORT));

    // We create a TcpListener and bind it to 127.0.0.1:3000
    let listener = TcpListener::bind(addr).await.expect(format!("[x] could not setup listener on port {}", PORT).as_str());
    println!("[*] Listening on port {}", PORT);

    // We start a loop to continuously accept incoming connections
    loop {
        let (stream, _) = listener.accept().await?;

        let game_copy = game.clone();
        // Use an adapter to access something implementing `tokio::io` traits as if they implement
        // `hyper::rt` IO traits.
        let io = TokioIo::new(stream);

        // Spawn a tokio task to serve multiple connections concurrently
        tokio::task::spawn(async move {
            // Finally, we bind the incoming connection to our `hello` service
            if let Err(err) = http1::Builder::new()
                // `service_fn` converts our function in a `Service`
                .serve_connection(io, service_fn(|req: Request<Incoming>| async {
                    game_copy.handle_request(req).await
                }) ).await
            {
                eprintln!("Error serving connection: {:?}", err);
            }
        });
    }
}

