use cosmic_text::fontdb::{Style, Weight};
use rollive_content::{style_name, system_font_families};

#[test]
fn style_names_follow_weight_and_slant() {
    assert_eq!(style_name(Weight::NORMAL, Style::Normal), "Regular");
    assert_eq!(style_name(Weight::NORMAL, Style::Italic), "Italic");
    assert_eq!(style_name(Weight::BOLD, Style::Italic), "Bold Italic");
    assert_eq!(style_name(Weight(650), Style::Oblique), "SemiBold Oblique");
    assert_eq!(style_name(Weight(950), Style::Normal), "Black");
}

#[test]
fn families_are_sorted_and_carry_their_styles() {
    let families = system_font_families();
    assert!(families.windows(2).all(|pair| pair[0].name < pair[1].name));
    assert!(families.iter().all(|family| !family.styles.is_empty()));
}
