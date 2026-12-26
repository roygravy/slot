#[test]
fn tags_are_the_groups_clean_label_drops() {
    let stem = "Pokemon - LeafGreen Version (USA, Europe) (Rev 1)";
    assert_eq!(
        slot_ui::label_tags(stem),
        vec!["USA, Europe".to_string(), "Rev 1".to_string()],
        "one tag per bracketed group, in filename order"
    );
    assert_eq!(slot_ui::clean_label(stem), "Pokemon: LeafGreen Version");
}

#[test]
fn a_cart_with_no_tags_gets_none() {
    assert!(slot_ui::label_tags("Metroid Fusion").is_empty());
}

#[test]
fn a_comma_inside_one_group_does_not_make_two_tags() {
    assert_eq!(slot_ui::label_tags("Game (USA, Europe)").len(), 1);
}

#[test]
fn trailing_article_moves_to_the_front() {
    use slot_ui::clean_label as c;
    assert_eq!(c("Legend of Zelda, The (USA)"), "The Legend of Zelda");
    assert_eq!(c("Legend of Zelda, The - A Link to the Past (USA)"), "The Legend of Zelda: A Link to the Past");
    assert_eq!(c("Bug's Life, A (Europe)"), "A Bug's Life");
    assert_eq!(c("Adventures of Lolo, An"), "An Adventures of Lolo");
    assert_eq!(c("Aventure, L' (France)"), "L'Aventure");
    assert_eq!(c("Roi Lion, Le (France)"), "Le Roi Lion");
    assert_eq!(c("Sims, Die (Germany)"), "Die Sims");
    assert_eq!(c("Spider-Man & Venom - Maximum Carnage (USA)"), "Spider-Man & Venom: Maximum Carnage");
    assert_eq!(c("Sonic, Tails"), "Sonic, Tails");
    assert_eq!(c("Rock, Paper"), "Rock, Paper");
}
