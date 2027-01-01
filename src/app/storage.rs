use crate::game::models::{MatchResult, PlayerProfile, ProfileRepository, SkillTree};
use crate::integrations::persistence::SqliteRepository;
use std::{
    path::PathBuf,
    sync::{
        Mutex,
        mpsc::{self, Receiver, Sender},
    },
};

pub enum Request {
    Load,
    Save(Box<PlayerProfile>),
    Finish(MatchResult),
    Unlock(SkillTree, String),
}
pub type Response = Result<(Option<PlayerProfile>, Vec<MatchResult>), String>;
pub struct Storage {
    pub send: Sender<Request>,
    pub receive: Mutex<Receiver<Response>>,
}

impl Storage {
    pub fn start(path: PathBuf) -> Self {
        let (send, requests) = mpsc::channel();
        let (responses, receive) = mpsc::channel();
        std::thread::spawn(move || {
            for request in requests {
                let response = (|| -> Result<_, Box<dyn std::error::Error>> {
                    if let Some(dir) = path.parent() {
                        std::fs::create_dir_all(dir)?;
                    }
                    let mut db = SqliteRepository::open(&path)?;
                    match request {
                        Request::Load => (),
                        Request::Save(p) => db.save(&p)?,
                        Request::Unlock(tree, id) => {
                            db.unlock_skill(&tree, &id)?;
                        }
                        Request::Finish(result) => {
                            db.record_result(&result)?;
                        }
                    }
                    let profile = db.load()?;
                    let history = if profile.is_some() {
                        db.history()?
                    } else {
                        vec![]
                    };
                    Ok((profile, history))
                })()
                .map_err(|e| e.to_string());
                if responses.send(response).is_err() {
                    break;
                }
            }
        });
        Self {
            send,
            receive: Mutex::new(receive),
        }
    }
}
