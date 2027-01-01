use negrous_perunous::game::models::*;

#[test]
fn specialization_requires_prior_skills_and_available_points() {
    let tree = SkillTree {
        character_id: "soldier".into(),
        nodes: vec![
            SkillNode {
                id: "precision".into(),
                required_level: 2,
                prerequisite: None,
            },
            SkillNode {
                id: "focus".into(),
                required_level: 2,
                prerequisite: Some("precision".into()),
            },
        ],
    };
    let mut progress = CharacterProgress::default();
    assert!(!progress.unlock(&tree, "precision"));
    progress.experience = 1000;
    assert!(!progress.unlock(&tree, "focus"));
    assert!(progress.unlock(&tree, "precision"));
    assert!(!progress.unlock(&tree, "focus"));
    progress.experience = 2000;
    assert!(!progress.unlock(&tree, "precision"));
    assert!(progress.unlock(&tree, "focus"));
}
