// time-bucketing logic aggregating raw usage log points into chart bars

use crate::app::state::UsageRange;
use crate::domain::UsagePoint;
use chrono::{Local, TimeZone};

// single aggregated bar slot for the token usage chart
#[derive(Clone, Debug)]
pub(crate) struct UsageBucket {
    pub(crate) label: String,
    pub(crate) tokens: i64,
    pub(crate) requests: i64,
    pub(crate) rate_limits: i64,
}

// fn bucketUsageHistory(points, range, now_ts)
// └── groups raw usage timestamps into hourly (24h) or daily buckets for charting
pub(crate) fn bucketUsageHistory(
    points: &[UsagePoint],
    range: UsageRange,
    now_ts: f64,
) -> Vec<UsageBucket> {
    match range {
        UsageRange::Hours24 => {
            let current_hour = ((now_ts / 3600.0).floor() as i64) * 3600;
            let start_hour = current_hour - 23 * 3600;
            let mut buckets: Vec<UsageBucket> = (0..24)
                .map(|index| {
                    let timestamp = start_hour + (index as i64) * 3600;
                    let label = Local
                        .timestamp_opt(timestamp, 0)
                        .single()
                        .map(|date_time| date_time.format("%H:00").to_string())
                        .unwrap_or_else(|| format!("{index}h"));
                    UsageBucket {
                        label,
                        tokens: 0,
                        requests: 0,
                        rate_limits: 0,
                    }
                })
                .collect();

            for point in points {
                let index =
                    ((point.created_at.floor() as i64 - start_hour).div_euclid(3600)) as isize;
                if point.created_at >= start_hour as f64
                    && index >= 0
                    && (index as usize) < buckets.len()
                {
                    let bucket = &mut buckets[index as usize];
                    bucket.tokens += point.total_tokens;
                    bucket.requests += 1;
                    if point.status_code == 429 {
                        bucket.rate_limits += 1;
                    }
                }
            }
            buckets
        }
        _ => {
            let days = match range {
                UsageRange::Days7 => 7_u32,
                UsageRange::Days14 => 14,
                UsageRange::Days30 => 30,
                UsageRange::CustomDays(custom) => custom.clamp(1, 90),
                UsageRange::Hours24 => 1,
            };
            let now_date = Local
                .timestamp_opt(now_ts as i64, 0)
                .single()
                .unwrap_or_else(Local::now);
            let today_start = now_date
                .date_naive()
                .and_hms_opt(0, 0, 0)
                .and_then(|naive| naive.and_local_timezone(Local).single())
                .map(|date_time| date_time.timestamp())
                .unwrap_or_else(|| (now_ts as i64 / 86_400) * 86_400);
            let start_day = today_start - ((days - 1) as i64) * 86_400;

            let mut buckets: Vec<UsageBucket> = (0..days)
                .map(|index| {
                    let timestamp = start_day + (index as i64) * 86_400;
                    let label = Local
                        .timestamp_opt(timestamp, 0)
                        .single()
                        .map(|date_time| date_time.format("%b %d").to_string())
                        .unwrap_or_else(|| format!("D{index}"));
                    UsageBucket {
                        label,
                        tokens: 0,
                        requests: 0,
                        rate_limits: 0,
                    }
                })
                .collect();

            for point in points {
                if point.created_at < start_day as f64 {
                    continue;
                }
                let day_index = ((point.created_at.floor() as i64 - start_day) / 86_400) as usize;
                if day_index < buckets.len() {
                    let bucket = &mut buckets[day_index];
                    bucket.tokens += point.total_tokens;
                    bucket.requests += 1;
                    if point.status_code == 429 {
                        bucket.rate_limits += 1;
                    }
                }
            }
            buckets
        }
    }
}
