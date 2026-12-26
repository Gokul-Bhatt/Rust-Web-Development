use std::io::{Error, ErrorKind};
use std::str::FromStr;
use warp::Filter;

// Question structure
#[derive(Debug)]
struct Question {
    id: QuestionId,
    title: String,
    content: String,
    tags: Option<Vec<String>>,
}

// QuestionId structure
#[derive(Debug)]
struct QuestionId(String);

// Constructor for Question
impl Question {
    fn new(id: QuestionId, title: String, content: String, tags: Option<Vec<String>>) -> Self {
        Question {
            id,
            title,
            content,
            tags,
        }
    }
}

// Implement FromStr for QuestionId
impl FromStr for QuestionId {
    type Err = std::io::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.is_empty() {
            false => Ok(QuestionId(s.to_string())),
            true => Err(Error::new(ErrorKind::InvalidInput, "No id provided")),
        }
    }
}

// Start the server
#[tokio::main]
async fn main() {
    let hello = warp::get().map(|| "Hello, World!");

    warp::serve(hello).run(([127, 0, 0, 1], 3030)).await;
}
