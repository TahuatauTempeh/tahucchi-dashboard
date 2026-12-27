// embedded live2d portrait gif, poke/annoyed sound effects, and japanese voice clips

// pixel-art 100x50 animated live2d portrait gif
pub(crate) const live2d_portrait_gif: &[u8] = include_bytes!("../../../../assets/tahucchi_live2d.gif");

// poke, annoyed, and ui click sound effects (all lightweight ogg opus)
pub(crate) const live2d_poke_sfx: &[u8] = include_bytes!("../../../../assets/sfx/poke.ogg");
pub(crate) const live2d_annoyed_sfx: &[u8] = include_bytes!("../../../../assets/sfx/annoyed.ogg");
pub(crate) const ui_click_sfx: &[u8] = include_bytes!("../../../../assets/sfx/ui_click.ogg");

// bundled japanese kuudere voice reaction clips paired with live2d_speeches
pub(crate) const live2d_voice_clips: &[&[u8]] = &[
    include_bytes!("../../../../assets/voices/line_0.ogg"),
    include_bytes!("../../../../assets/voices/line_1.ogg"),
    include_bytes!("../../../../assets/voices/line_2.ogg"),
    include_bytes!("../../../../assets/voices/line_3.ogg"),
    include_bytes!("../../../../assets/voices/line_4.ogg"),
    include_bytes!("../../../../assets/voices/line_5.ogg"),
    include_bytes!("../../../../assets/voices/line_6.ogg"),
    include_bytes!("../../../../assets/voices/line_7.ogg"),
    include_bytes!("../../../../assets/voices/line_8.ogg"),
    include_bytes!("../../../../assets/voices/line_9.ogg"),
    include_bytes!("../../../../assets/voices/line_10.ogg"),
    include_bytes!("../../../../assets/voices/line_11.ogg"),
];

// english dialogue lines shown above the live2d portrait when poked
pub(crate) const live2d_speeches: &[&str] = &[
    "...Oh. What are you staring at?",
    "Ah—! ...What? Don't poke me out of nowhere.",
    "Eek—! Hey... watch where you're clicking.",
    "Hmph... do you really have nothing better to do?",
    "Tch... poke me again and I'm ignoring you.",
    "Ngh... you're annoying, you know that?",
    "...Mm? What is it?",
    "*yawn* ...I'm sleepy, you know.",
    "Eh...? I'm not bored or anything.",
    "Jeez... you're persistent.",
    "Hey... give it a rest already.",
    "*sigh* ...You really are a handful.",
];

// speech indices used for calm pokes
pub(crate) const calm_speech_indices: &[usize] = &[0, 1, 2, 6, 7, 8];

// speech indices used when tahucchi is annoyed from rapid poking
pub(crate) const annoyed_speech_indices: &[usize] = &[3, 4, 5, 9, 10, 11];
