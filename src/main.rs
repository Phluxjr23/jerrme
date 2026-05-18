use reqwest::blocking::Client;
use serde::Deserialize;
use rand::Rng;
use chrono::{DateTime, Utc, Duration};

#[derive(Deserialize, Debug)]
struct Feed {
    feed: Vec<FeedItem>,
}

#[derive(Deserialize, Debug)]
struct FeedItem {
    post: Post,
    reason: Option<serde_json::Value>, // present on reposts
}

#[derive(Deserialize, Debug)]
struct Post {
    uri: String,
    author: Author,
    record: Record,
    embed: Option<Embed>,
    #[serde(rename = "indexedAt")]
    indexed_at: String,
}

#[derive(Deserialize, Debug)]
struct Author {
    handle: String,
    #[serde(rename = "displayName")]
    display_name: Option<String>,
}

#[derive(Deserialize, Debug)]
struct Record {
    text: String,
}

#[derive(Deserialize, Debug)]
struct Embed {
    images: Option<Vec<Image>>,
}

#[derive(Deserialize, Debug)]
struct Image {
    alt: Option<String>,
}

fn random_cursor() -> String {
    let mut rng = rand::thread_rng();
    let start: DateTime<Utc> = "2022-11-01T00:00:00Z".parse().unwrap();
    let now = Utc::now();
    let range = (now - start).num_seconds();
    let offset = rng.gen_range(0..range);
    let random_dt = start + Duration::seconds(offset);
    random_dt.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

fn format_embed(embed: &Option<Embed>) -> Option<String> {
    let embed = embed.as_ref()?;
    let images = embed.images.as_ref()?;
    if images.is_empty() {
        return None;
    }

    let parts: Vec<String> = images.iter().map(|img| {
        match img.alt.as_deref().filter(|s| !s.is_empty()) {
            Some(alt) => format!("[image: {}]", alt),
            None => "[image]".to_string(),
        }
    }).collect();

    Some(parts.join(" "))
}

fn get_random_post(handle: &str) -> Result<Post, Box<dyn std::error::Error>> {
    let client = Client::new();
    let base_url = "https://public.api.bsky.app/xrpc/app.bsky.feed.getAuthorFeed";

    for _ in 0..5 {
        let cursor = random_cursor();
        let resp = client
            .get(base_url)
            .query(&[("actor", handle), ("limit", "100"), ("cursor", &cursor)])
            .send()?
            .json::<Feed>()?;

        let posts: Vec<Post> = resp.feed
            .into_iter()
            .filter(|item| item.reason.is_none()) // exclude reposts
            .map(|item| item.post)
            .collect();

        if !posts.is_empty() {
            let mut rng = rand::thread_rng();
            let idx = rng.gen_range(0..posts.len());
            return Ok(posts.into_iter().nth(idx).unwrap());
        }
    }

    Err("couldn't find any posts after 5 attempts".into())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let handle = "jcsalterego.bsky.social";
    let post = get_random_post(handle)?;

    let display_name = post.author.display_name.as_deref().unwrap_or(&post.author.handle);
    let post_id = post.uri.split('/').last().unwrap_or("unknown");
    let url = format!("https://bsky.app/profile/{}/post/{}", post.author.handle, post_id);

    let mut text = post.record.text.clone();
    if let Some(embed_str) = format_embed(&post.embed) {
        if text.is_empty() {
            text = embed_str;
        } else {
            text = format!("{}\n{}", text, embed_str);
        }
    }

    println!("author: {} (@{})", display_name, post.author.handle);
    println!("date:   {}", post.indexed_at);
    println!("text:   {}", text);
    println!("url:    {}", url);

    Ok(())
}
