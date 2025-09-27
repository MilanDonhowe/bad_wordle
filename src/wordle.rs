use async_openai::config::OpenAIConfig;
use async_openai::error::OpenAIError;
use async_openai::types::{ChatCompletionRequestDeveloperMessage, ChatCompletionRequestSystemMessageArgs, ChatCompletionRequestUserMessageArgs};
use async_openai::{Client, types::{CreateCompletionRequestArgs}};
use hyper::{Request, Response};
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
{\"user_guesses\":[\"aaaaa\",\"aaaaa\",\"aaaaa\",\"aaaaa\",\"aaaaa\"]}
\"Do... do you need professional help?\"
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

    pub async fn handle_request(&self, req: Request<Incoming>) 
        -> Result<Response<BoxBody<Bytes, hyper::Error>>, hyper::Error>
    {
        let res = match req.uri().path() {
            "/wordle" => Ok(Response::new(full(format!("{}", self.word)))),
            "/insult" => {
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
                    Ok(insult) => Ok(Response::new(full(format!("{}", insult)))),
                    Err(e) => {
                        // handle the case where we don't have a working LLM API ;-;
                        eprintln!("{}", e);
                        let mut api_error = Response::new(full("Internal error handling LLM API."));
                        *api_error.status_mut() = StatusCode::INTERNAL_SERVER_ERROR;
                        Ok(api_error)
                    }
                }
                

            }
            _ => {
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
            "model": "gpt-5-nano",
            "store": false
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

