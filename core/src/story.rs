//! The story: lost things wait at the last stop of tram line 9.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who { You, Otto, Varga, Mira, Leon, Sam }

impl Who {
    pub fn name(self) -> &'static str {
        match self {
            Who::You => "You",
            Who::Otto => "Otto, tram driver",
            Who::Varga => "Mrs. Varga",
            Who::Mira => "Mira",
            Who::Leon => "Leon",
            Who::Sam => "Sam",
        }
    }
}

pub struct Chapter {
    pub level: &'static str,
    pub title: &'static str,
    pub intro: &'static [(Who, &'static str)],
    pub outro: &'static [(Who, &'static str)],
}

use Who::*;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        level: "lantern", title: "The last stop",
        intro: &[
            (Otto, "So you are the new keeper of the lost property office! I am Otto. I have been driving line 9 for forty years."),
            (Otto, "People forget things on my tram. Most of them come here broken, and nobody has mended anything in ages."),
            (Otto, "Start with my hand lantern. It gets dark early at the last stop. I will tell you what to do."),
        ],
        outro: &[
            (Otto, "Look at that, it shines! I had almost forgotten how bright it was."),
            (Otto, "The shelf behind you is full. Each thing belongs to somebody. Shall we find out to whom?"),
        ],
    },
    Chapter {
        level: "clock", title: "Five to seven",
        intro: &[
            (Varga, "Good morning. I am told you have my alarm clock. It stopped at five to seven, the day I retired from the post office."),
            (Varga, "I never needed to get up early again. And yet I miss the ringing, imagine that."),
        ],
        outro: &[
            (Varga, "There it is, that dreadful, wonderful noise."),
            (Varga, "I might get up early after all. The market is nicest before eight."),
        ],
    },
    Chapter {
        level: "player", title: "Side B",
        intro: &[
            (Leon, "Hey. Did someone hand in a blue cassette player? There is a tape in it. My mother is singing on side B."),
            (Leon, "I play the accordion at the market now. There is one bit of her song that I can not remember."),
        ],
        outro: &[
            (Leon, "That is her. Wait, listen. This is the part!"),
            (Leon, "Thank you. If you hear somebody practising at midnight, please do not call the police."),
        ],
    },
    Chapter {
        level: "tram", title: "Number nine",
        intro: &[
            (Mira, "Is my tram here? It is red and it has a tiny driver. Grandpa made it. He drove the real one before Otto did."),
            (Mira, "The driver fell down. He is very brave, but he has a crack."),
        ],
        outro: &[
            (Mira, "The crack is gold now! He looks like a hero."),
            (Mira, "Otto says that a line lives as long as somebody waits for it. I always wait for it."),
        ],
    },
    Chapter {
        level: "camera", title: "Twenty-four pictures",
        intro: &[
            (Varga, "It is me again. This camera belonged to my husband. He took it on the very first ride of line 9."),
            (Varga, "The film is still inside. I never dared to open it. You have steadier hands than I do."),
        ],
        outro: &[
            (Varga, "Click. Just like then."),
            (Varga, "I will have the film developed. If there are pictures of the opening day, the whole street should see them."),
        ],
    },
    Chapter {
        level: "console", title: "High score",
        intro: &[
            (Sam, "Parcel for you! Just kidding, I am here for the purple game console. My sister and I shared it."),
            (Sam, "She moved away last year. Her high score is still on it. I have been trying to beat it ever since."),
        ],
        outro: &[
            (Sam, "It works! And her score is still there. Good. I mean, bad. No, good."),
            (Sam, "I will send her a picture. Maybe she will come over for a rematch."),
        ],
    },
    Chapter {
        level: "radio", title: "The evening news",
        intro: &[
            (Otto, "This radio stood in the drivers' room. We listened to it during every break."),
            (Otto, "The city council is on the air tonight. They say it is about our line. I would rather know."),
        ],
        outro: &[
            (Otto, "Did you hear that? They want to close line 9. Too few passengers, they say."),
            (Otto, "Forty years. Well. The kettle is on, if you want some tea."),
        ],
    },
    Chapter {
        level: "musicbox", title: "The same song",
        intro: &[
            (Leon, "Otto told me about the line. Without it, nobody gets to the market. And I can not carry an accordion that far."),
            (Leon, "I found this music box in your window. I know the melody on its drum. Can you make it play?"),
        ],
        outro: &[
            (Leon, "It is my mother's song. She must have learned it from a box like this one."),
            (Leon, "I have an idea. This street has a song. All it needs now is an evening."),
        ],
    },
    Chapter {
        level: "watch", title: "On time",
        intro: &[
            (Mira, "This is Grandpa's watch. All the drivers had one. It is why the nine was never late."),
            (Mira, "Otto lost his. If the line closes, I want to give him this one. But it has to tick."),
        ],
        outro: &[
            (Mira, "Tick, tick, tick. It sounds like a very small tram."),
            (Mira, "I will not give it to him because the line closes. I will give it to him because it stays open!"),
        ],
    },
    Chapter {
        level: "phone", title: "Everyone is invited",
        intro: &[
            (Sam, "Ouch. My phone met the tram rails. The rails won."),
            (Sam, "I deliver to every door in this district. If it wakes up, I can invite them all. Leon wants a big evening at the last stop."),
        ],
        outro: &[
            (Sam, "Alive! Three hundred and twelve messages. All right, one more: Saturday, last stop, bring a chair."),
            (Sam, "My sister wrote back. She is coming. By tram, she says."),
        ],
    },
    Chapter {
        level: "telephone", title: "A call to the city",
        intro: &[
            (Varga, "This is the telephone of your own office. I used to connect calls to it when I was young."),
            (Varga, "Repair it, dear. I am going to ring up the city council, and I want it to sound important."),
        ],
        outro: &[
            (Varga, "Good afternoon, this is Varga from the last stop. No, I will not hold the line. We are holding the line already."),
            (Varga, "They are coming on Saturday. I told them to bring a chair."),
        ],
    },
    Chapter {
        level: "projector", title: "Saturday",
        intro: &[
            (Otto, "The square is full of people. They all came by tram, I had to drive five extra rounds!"),
            (Varga, "The film from the camera is ready. But the old projector is not. Would you?"),
            (Mira, "Hurry, it is getting dark!"),
        ],
        outro: &[
            (Mira, "That is Grandpa! And that is the first number nine!"),
            (Leon, "Ready when you are. From the top, and everybody sings."),
            (Otto, "The lady from the council missed her car home. She took the tram. She says she will need it tomorrow as well."),
            (Otto, "The line stays. And people will keep forgetting things on it. See you on Monday, keeper."),
        ],
    },
];
