//! Year 1, "While the wind comes back": scenes in script order. Text is the script's English dialogue in plain
//! ASCII. Add new scenes at the end with the script's number as id; never change a released id.

use super::{Cond::*, Effect::*, Line, Place::*, Scene, Voice::{self, *}, Who::{self, *}};

const fn l(who: Who, voice: Voice, text: &'static str) -> Line { Line { who, voice, text } }

pub static SCENES: &[Scene] = &[
    // Prologue: The Letter
    Scene { id: 1, title: "The Last Cart", when: &[], effects: &[],
        lines: &[
            l(Card, Both, "Dear Wren,\nIf you're reading this, the kettle's on the second shelf and the ink is in the drawer. Everything else, the valley will teach you.\nI've left you the farm, a mill people will sigh about, and a book with far too many empty pages. Finish it for me. Slowly.\nBiscuit will pretend he doesn't need you. He does.\nMira"),
            l(Pell, Both, "Windmere, you said? Nobody's asked me for Windmere in years."),
            l(Pell, Both, "Wind went quiet there, the old folks say. Like the valley's holding its breath."),
            l(Wren, A, "Wind can go quiet?"),
            l(Pell, A, "Anything can, if it's sad enough. Ask the miller. Oh. Right. Sorry, friend."),
            l(Act, B, "(Wren folds the letter without a word.)"),
            l(Pell, B, "Quiet one. You'll fit right in."),
        ],
        journal: ("The cart driver says the wind went quiet here. Wind can go quiet?",
                  "Read Mira's letter again on the road. Didn't say much to the driver.") },
    Scene { id: 2, title: "The Post Office", when: &[After(1), Near(PostOffice, 3.0)], effects: &[],
        lines: &[
            l(Ezra, Both, "You must be Wren. You have her way of squinting at signs."),
            l(Ezra, Both, "I'm Ezra. Post, archive, school on Tuesdays. Also the only person here who can read Mira's handwriting."),
            l(Act, Both, "(Ezra hands over a key and a thick leather book: Atlas of Windmere.)"),
            l(Ezra, Both, "The key's for the farmhouse. The book is for you. She was very clear about that part."),
            l(Wren, A, "Is that everything?"),
            l(Ezra, A, "Everything for today. There are other letters. She was very particular about when."),
            l(Wren, A, "When?"),
            l(Ezra, A, "When the wind comes back. Her words, not mine. I only deliver."),
            l(Wren, B, "You knew her well?"),
            l(Ezra, B, "Everyone knew her. Fewer people talked to her, near the end. That's a story for warmer weather."),
            l(Ezra, Both, "One more thing. Tobias Fernsby has the farm next to yours. Don't knock before nine. Don't knock after five."),
            l(Ezra, Both, "Honestly? Don't knock."),
        ],
        journal: ("Ezra gave me a key and her atlas. There are more letters, \"when the wind comes back\".",
                  "Ezra knew her. Everyone did. Fewer people talked to her near the end, he said.") },
    Scene { id: 3, title: "Biscuit's Bench", when: &[After(2), Near(Bench, 4.0), FromPhase(0.6)], effects: &[Bond(1), FeedBiscuit],
        lines: &[
            l(Act, Both, "(A black and white dog sits on the bench by the house, eyes on the road.)"),
            l(Wren, A, "Hey. You must be Biscuit."),
            l(Biscuit, A, "[ Biscuit's ears twitch, but he doesn't turn. ]"),
            l(Act, B, "(Wren crouches beside him and holds out a hand.)"),
            l(Biscuit, B, "[ Biscuit sniffs the hand, wags once, then looks back at the road. ]"),
            l(Act, Both, "Biscuit is waiting for someone. Wren leaves food by the bench each evening."),
            l(Card, Both, "The atlas's first page: the house, two fields, a broken greenhouse, the bench. Under it, in Mira's hand:\nStart where your feet are. M."),
        ],
        journal: ("Met Biscuit. He's waiting for someone. I left food by the bench.",
                  "A dog on the bench, eyes on the road. I left a bowl and a blanket.") },
];
