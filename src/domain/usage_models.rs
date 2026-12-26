// token usage domain models

// aggregated token and rate-limit totals for a single ai model
#[derive(Clone, Debug)]
pub struct ModelUsage {
    // model identifier string (for example "openai/gpt-oss-120b")
    pub model: String,
    // number of api requests logged
    pub requests: i64,
    // sum of prompt input tokens
    pub prompt_tokens: i64,
    // sum of generated completion tokens
    pub completion_tokens: i64,
    // combined prompt plus completion tokens
    pub total_tokens: i64,
    // count of http 429 rate-limit responses
    pub rate_limits: i64,
}

// one timestamped data point plotted on the usage tab bar graph
#[derive(Clone, Debug)]
pub struct UsagePoint {
    // unix epoch timestamp in seconds
    pub created_at: f64,
    // total tokens used by this request
    pub total_tokens: i64,
    // http status code (429 marks a rate-limit hit)
    pub status_code: i64,
}
