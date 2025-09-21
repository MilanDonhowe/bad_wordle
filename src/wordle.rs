use hyper::{Request, Response};
use hyper::body::{Bytes, Incoming};
use http_body_util::{combinators::BoxBody, BodyExt};
use hyper::{Method, StatusCode};
use http_body_util::{Empty, Full};

#[derive(Debug, Clone)]
pub(crate) struct WordleGame {
    pub word: String,
    pub api_client: reqwest::Client,
    pub api_token: String
}

const API_PROMPT: &str = "You are an LLM.
"; 

impl WordleGame {

    // in the future, it probably makes more sense to have a single global Client object
    // external to a Wordle game instance since we could have many concurrent requests at a point
    pub fn new (word: String, api_client: reqwest::Client) -> WordleGame {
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
                // need to make API call to my LLM provider
                match self.get_llm_insult().await {
                    Ok(insult) => Ok(Response::new(full(format!("{}", insult)))),
                    Err(_) => {
                        // handle the case where we don't have a working LLM API ;-;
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


    async fn get_llm_insult(&self) -> Result<String, reqwest::Error> {
        let mut map = std::collections::HashMap::new();
        map.insert("model", "value");
        map.insert("input", API_PROMPT);
        
        // it would probably make sense to make the API endpoint itself a little abstracted to make it easier to
        // support other LLM providers, but frankly, I don't envision myself using another API for this type of joke app.
        let response = self.api_client.post("https://api.openai.com/v1/responses")
            .json(&map)
            .bearer_auth("openai_token")
            .send().await?;




        Ok("placeholder".to_string())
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

