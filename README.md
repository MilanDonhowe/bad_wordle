# Bad Wordle
Wordle that insults you like the big dumb bumbling human you are.


## Built with:
- Minimal backend written in Rust with Hyper.
- Also uses reqwest because I didn't want to bother with hyper http primitives to setup my own client to hit an external LLM API. 
- Shmookey's 5 letter word list: [https://gist.githubusercontent.com/shmookey/b28e342e1b1756c4700f42f17102c2ff/raw/ed4c33a168027aa1e448c579c8383fe20a3a6225/WORDS]
- Frontend is a fork of VVordle by Evan You because I also don't want to bother with frontend development.
    - Probably in violation of the license 
- OpenAI [20b oss model](https://huggingface.co/openai/gpt-oss-20b) accessed via OpenAI's online API.  


Made for comedic purposes.  
Obviously non-commerical in nature.