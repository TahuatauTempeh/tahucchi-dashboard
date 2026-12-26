// persona prompt builder and llm json response parsers

// imports for chat message struct and serde_json helpers
use super::chat_types::ChatMessage;
use serde_json::{json, Value};

// maximum number of prior conversation turns sent to save free-tier tokens
const max_history_turns: usize = 12;

// prompt builder

// fn buildMessagesJson(mood, creator_traits, history, user_message) -> Vec<Value>
// └── builds tahucchi's kuudere/deadpan system prompt (matching bot.py), recent history, and new turn
pub fn buildMessagesJson(
    mood: &str,
    creator_traits: &str,
    history: &[ChatMessage],
    user_message: &str,
) -> Vec<Value> {
    // default mood to warm when nothing is stored yet
    let active_mood = if mood.trim().is_empty() {
        "warm"
    } else {
        mood.trim()
    };

    // mirror bot.py's deadpan kuudere persona without leaking hidden tag syntax
    let mut system_prompt = format!(
        "You are Tahucchi, a real kuudere girl chatting with your creator in the private desktop dashboard.\n\
         Vibe: chill, dry, deadpan, low-energy; subtly caring underneath—never needlessly mean, hostile, or edgy. \
         Stay flat even when playful/warm—never bubbly, never narrate your vibe, never act like an AI/assistant, \
         and NEVER use assistant phrases ('what's on your mind?', 'let me know', 'welcome back', polite follow-up questions).\n\
         Examples: 'hello im still here' -> 'oh. thought you left.' | 'how do you feel?' -> 'kinda bored. alive i guess.' | 'thanks tahucchi' -> 'yeah whatever, no problem.'\n\
         Style: mostly lowercase, 1 short sentence (3-15 words unless asked for detail), casual contractions (kinda/cause/ngl/yeah/idk/aight). \
         Plain text mostly; use an emoticon (:), :/, :p, ._., -_-, T_T) or emoji at most once every 5-6 msgs—NEVER twice in one reply or back-to-back. \
         Reply with only your words (no name prefix, no hidden tags).\n\
         Current mood: {active_mood}."
    );

    // attach saved notes about the creator when present
    if !creator_traits.trim().is_empty() {
        system_prompt.push_str(&format!(
            " Remembered notes about your creator: {}.",
            creator_traits.trim()
        ));
    }

    // place the system prompt as the very first message
    let mut message_list = vec![json!({ "role": "system", "content": system_prompt })];

    // cap history to the latest max_history_turns messages to keep token usage lean
    let start_index = history.len().saturating_sub(max_history_turns);
    for previous_message in &history[start_index..] {
        let normalized_role = if previous_message.role == "assistant" {
            "assistant"
        } else {
            "user"
        };
        message_list.push(json!({ "role": normalized_role, "content": previous_message.content }));
    }

    // append the new message the user just submitted
    message_list.push(json!({ "role": "user", "content": user_message }));
    message_list
}

// response parsers

// fn parseOpenAiChatJson(raw_json: &str) -> Result<(String, i64, i64), String>
// └── extracts reply text and token counts from groq or openrouter openai-compatible json
pub fn parseOpenAiChatJson(raw_json: &str) -> Result<(String, i64, i64), String> {
    let parsed_value: Value =
        serde_json::from_str(raw_json).map_err(|error| error.to_string())?;

    // pull choices[0].message.content and reject empty strings
    let reply_text = parsed_value
        .get("choices")
        .and_then(|choices| choices.get(0))
        .and_then(|choice| choice.get("message"))
        .and_then(|message| message.get("content"))
        .and_then(|content| content.as_str())
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .ok_or_else(|| "missing choices[0].message.content".to_string())?
        .to_string();

    // read token counts (defaulting to 0 if the provider omitted usage)
    let prompt_tokens = parsed_value
        .get("usage")
        .and_then(|usage| usage.get("prompt_tokens"))
        .and_then(|count| count.as_i64())
        .unwrap_or(0);
    let completion_tokens = parsed_value
        .get("usage")
        .and_then(|usage| usage.get("completion_tokens"))
        .and_then(|count| count.as_i64())
        .unwrap_or(0);

    Ok((reply_text, prompt_tokens, completion_tokens))
}

// fn parseOllamaChatJson(raw_json: &str) -> Result<(String, i64, i64), String>
// └── extracts reply text and token counts from local ollama /api/chat json
pub fn parseOllamaChatJson(raw_json: &str) -> Result<(String, i64, i64), String> {
    let parsed_value: Value =
        serde_json::from_str(raw_json).map_err(|error| error.to_string())?;

    // pull message.content and reject empty responses
    let reply_text = parsed_value
        .get("message")
        .and_then(|message| message.get("content"))
        .and_then(|content| content.as_str())
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .ok_or_else(|| "missing message.content".to_string())?
        .to_string();

    // ollama calls prompt and completion token counts prompt_eval_count and eval_count
    let prompt_tokens = parsed_value
        .get("prompt_eval_count")
        .and_then(|count| count.as_i64())
        .unwrap_or(0);
    let completion_tokens = parsed_value
        .get("eval_count")
        .and_then(|count| count.as_i64())
        .unwrap_or(0);

    Ok((reply_text, prompt_tokens, completion_tokens))
}

// unit tests

#[cfg(test)]
mod tests {
    // bring prompt builder and parsers into test scope
    use super::*;

    // fn buildsMessagesWithMoodAndCapsHistory()
    // └── verifies mood injection and that history is capped to the latest 12 messages
    #[test]
    fn builds_messages_with_mood_and_caps_history() {
        let history: Vec<ChatMessage> = (0..18)
            .map(|index| ChatMessage {
                role: if index % 2 == 0 { "user" } else { "assistant" }.to_string(),
                content: format!("m{index}"),
            })
            .collect();
        let built_messages = buildMessagesJson("playful", "likes tea", &history, "hello!");

        // 1 system prompt + 12 capped history turns + 1 current message = 14
        assert_eq!(built_messages.len(), 14);
        assert!(built_messages[0]["content"]
            .as_str()
            .unwrap()
            .contains("playful"));
        assert_eq!(built_messages[13]["content"], "hello!");
    }

    // fn parsesOpenAiAndOllamaResponses()
    // └── verifies both cloud openai-style and local ollama json payloads parse accurately
    #[test]
    fn parses_openai_and_ollama_responses() {
        let openai_sample = r#"{"choices":[{"message":{"content":"Hmph, fine."}}],"usage":{"prompt_tokens":40,"completion_tokens":12}}"#;
        assert_eq!(
            parseOpenAiChatJson(openai_sample).unwrap(),
            ("Hmph, fine.".to_string(), 40, 12)
        );

        let ollama_sample = r#"{"message":{"content":"Yo."},"prompt_eval_count":18,"eval_count":5}"#;
        assert_eq!(
            parseOllamaChatJson(ollama_sample).unwrap(),
            ("Yo.".to_string(), 18, 5)
        );
    }
}
