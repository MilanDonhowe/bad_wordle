import { Ref } from "vue";
import { LetterState, GameState } from "./types";

/* API functions */
//const ENDPOINT = 'http://127.0.0.1:3001/api'
const ENDPOINT = '/api'
export async function getWordOfTheDayRemote(){
    const word_response = await fetch(`${ENDPOINT}/wordle`);
    if (word_response.status === 200) {
        return await word_response.text()

    }
    throw new WebTransportError("could not acquire word-of-the-day from remote");
}

export async function getAIResponse(board:  {letter: string; state: LetterState;}[][], gameState: GameState){
    const board_copy = board.map(row => row.map(x => x.letter).join('')).filter(x => x.length > 0);

    console.log('[*] asking for insult from AI');

    const added_msg = (gameState === GameState.LOSS) ? 'END-LOSS' : ( (gameState === GameState.WIN) ? 'END-WIN' : '' );

    const AI_Response = await fetch(`${ENDPOINT}/insult`, {
        method: "POST",
        // fancy little string magic
        body: `[${board_copy.map(x => `"${x}"`).join()}]`+added_msg
    });
    if (AI_Response.status === 200){
        return await AI_Response.text();
    }
    throw new WebTransportError("could not get AI response");
    
}