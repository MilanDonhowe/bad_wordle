use async_openai::config::OpenAIConfig;
use async_openai::error::OpenAIError;
use async_openai::types::{ChatCompletionRequestDeveloperMessage, ChatCompletionRequestSystemMessageArgs, ChatCompletionRequestUserMessageArgs};
use async_openai::{Client, types::{CreateCompletionRequestArgs}};
use hyper::header::HeaderValue;
use hyper::{Method, Request, Response};
use hyper::body::{Body, Bytes, Incoming};
use http_body_util::{combinators::BoxBody, BodyExt};
use hyper::{StatusCode};
use http_body_util::{Empty, Full};
use serde_json::{json, Value};


#[derive(Debug, Clone)]
pub(crate) struct WordleGame {
    pub word: String,
    pub api_client: Client<OpenAIConfig>
}

// tune per needs
const API_PROMPT: &str = "You are an sassy but safe-for-work insult machine for a version of the game wordle.  
You will be given someone's attempts at guessing the 5-letter wordle word and generate a funny, pithy insult.

Here's an example interaction:
---
{\"user_guesses\":[\"aaaaa\",\"aaaaa\",\"aaaaa\"]}
\"Do... do you need professional help?\"
---
You will also be given a single word that indicates the if it's an end game as in \"END-WIN\" or \"END-LOSS\"
so for instance
---
{\"user_guesses\":[\"aaaaa\",\"aaaaa\",\"aaaaa\",\"aaaaa\",\"aaaaa\",\"aaaaa\"]} END-WIN
\"Wow, you actually won.  Congratulations...\"
---
"; 


impl WordleGame {

    // in the future, it probably makes more sense to have a single global Client object
    // external to a Wordle game instance since we could have many concurrent requests at a point
    pub fn new (word: String, api_client: Client<OpenAIConfig>) -> WordleGame {
        WordleGame {
            word,
            api_client
        }
    }

    // TODO: remove references to this code in production.
    // I don't really want to publish an API that trivially bypasses CORS.
    #[allow(dead_code)]
    fn add_cors_header(&self, response: &mut Response<BoxBody<Bytes, hyper::Error>>) -> () {
        response.headers_mut().append(hyper::header::ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
    }

    pub async fn handle_request(&self, req: Request<Incoming>) 
        -> Result<Response<BoxBody<Bytes, hyper::Error>>, hyper::Error>
    {
        let res = match (req.method(), req.uri().path()) {
            (&Method::GET, "/wordle") => {
                let mut response = Response::new(full(format!("{}", self.word)));
                //self.add_cors_header(&mut response);
                Ok(response)
            },
            (&Method::POST, "/insult") => {
                // Should I be moving this request size check to a general purpose middleware?
                // Hmm....
                // prevent insane large requests to our service
                let guess = req.body().size_hint().upper().unwrap_or(std::u64::MAX);
                // 1kb maximum
                if guess > 1024 {
                    let mut resp = Response::new(full("Body too big"));
                    *resp.status_mut() = hyper::StatusCode::PAYLOAD_TOO_LARGE;
                    return Ok(resp);
                }
                let whole_body = req.collect().await?.to_bytes();
                let user_guess  = match String::from_utf8(whole_body.to_vec()){
                    Ok(unicode_val) => unicode_val,
                    Err(_) => {
                        let mut resp = Response::new(full("Invalid unicode payload"));
                        *resp.status_mut() = hyper::StatusCode::BAD_REQUEST;
                        return Ok(resp)
                    }
                };
                // need to make API call to my LLM provider
                match self.get_llm_insult(user_guess).await {
                    Ok(insult) => {
                        let mut response =Response::new(full(format!("{}", insult)));
                        //self.add_cors_header(&mut response);
                        Ok(response)
                    },
                    Err(e) => {
                        // handle the case where we don't have a working LLM API ;-;
                        eprintln!("{}", e);
                        let mut api_error = Response::new(full("Internal error handling LLM API."));
                        *api_error.status_mut() = StatusCode::INTERNAL_SERVER_ERROR;
                        Ok(api_error)
                    }
                }
            },
            // static file loading
            (&Method::GET, path) => {
                // we should load static files into our memory rather than reading them per request
                let mut not_implemented = Response::new(empty());
                *not_implemented.status_mut() = StatusCode::IM_A_TEAPOT;
                Ok(not_implemented)
            },
            (_, _) => {
                let mut not_found = Response::new(empty());
                *not_found.status_mut() = StatusCode::NOT_FOUND;
                Ok(not_found)
            },
        };

        res
    }


    async fn get_llm_insult(&self, user_guess: String) -> Result<String, OpenAIError> {
        // openai time

        let response: Value = self.api_client.chat().create_byot(json!({
            "messages":[
                {
                    "role":"developer",
                    "content": API_PROMPT
                },
                {
                    "role": "user",
                    "content": user_guess
                }
            ],
            "model": "gpt-4.1-nano",
            "store": false,
            "max_completion_tokens": 300
        })).await?;

        let insult = response["choices"][0]["message"]["content"].as_str().unwrap_or_else(||{
            "No response from LLM".into()
        });
        
        Ok(insult.into())
    }
}


// helpful utility functions from the guide
fn empty() -> BoxBody<Bytes, hyper::Error> {
    Empty::<Bytes>::new()
        .map_err(|never| match never {})
        .boxed()
}

fn full<T: Into<Bytes>>(chunk: T) -> BoxBody<Bytes, hyper::Error> {
    Full::new(chunk.into())
        .map_err(|never| match never {})
        .boxed()
}

