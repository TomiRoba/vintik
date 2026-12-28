//! The story: a workshop on wheels goes around the world, one customer after the other.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who { You, Otto, Varga, Mira, Leon, Sam, Nadia, Arun, Tashi, Hana, Stepan, Rosa }

impl Who {
    pub fn name(self) -> &'static str {
        match self {
            Who::You => "You",
            Who::Otto => "Otto, tram driver",
            Who::Varga => "Mrs. Varga",
            Who::Mira => "Mira",
            Who::Leon => "Leon",
            Who::Sam => "Sam, courier",
            Who::Nadia => "Nadia",
            Who::Arun => "Arun",
            Who::Tashi => "Tashi",
            Who::Hana => "Hana",
            Who::Stepan => "Stepan, conductor",
            Who::Rosa => "Rosa",
        }
    }
}

/// Name of the recording of a line, without folder and ending. The hero has two: f for a woman, m for a man.
pub fn line_id(c: &Chapter, outro: bool, line: usize, hero: Option<bool>) -> String {
    let part = if outro { "out" } else { "in" };
    let voice = hero.map_or("", |woman| if woman { "-f" } else { "-m" });
    format!("{}-{part}-{}{voice}", c.level, line + 1)
}

pub struct Chapter {
    pub level: &'static str,
    /// Where the van stops.
    pub place: &'static str,
    pub title: &'static str,
    pub intro: &'static [(Who, &'static str)],
    pub outro: &'static [(Who, &'static str)],
}

use Who::*;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        level: "lantern", place: "Vienna", title: "The first customer",
        intro: &[
            (Otto, "Good evening! A workshop on wheels, right at my tram stop? I am Otto. I have been driving line 9 for forty years."),
            (You, "Good evening! I travel around the world and mend things. You are the very first customer."),
            (Otto, "Then start with my hand lantern. It gets dark early at the last stop. I will tell you what to do."),
        ],
        outro: &[
            (Otto, "Look at that, it shines! I had almost forgotten how bright it was."),
            (You, "It only wanted a new bulb and a bit of patience."),
            (You, "And this sticker with a little screw is our guarantee. If the lantern ever goes out, I will come back and mend it for free."),
            (Otto, "For free? And how long does that last?"),
            (You, "As long as the thing itself. My grandmother put a little screw on everything she mended. She used to say: whoever mends a thing answers for it."),
            (Otto, "Are you driving on along the Danube? Say hello to Mrs. Varga in Budapest. She has an alarm clock that needs you."),
        ],
    },
    Chapter {
        level: "clock", place: "Budapest", title: "Five to seven",
        intro: &[
            (Varga, "Good morning. Otto wrote to me about you, and about the little screw on his lantern. This is my alarm clock. It stopped at five to seven, the day I retired from the post office."),
            (You, "Five to seven? Then it had only five minutes left to hold out."),
            (Varga, "I never needed to get up early again. And yet I miss the ringing, imagine that."),
        ],
        outro: &[
            (Varga, "There it is, that dreadful, wonderful noise."),
            (You, "I put the spring in new. It will ring for another thirty years."),
            (Varga, "I might get up early after all. The baths are nicest before eight. And you should drive south, dear, to the sea."),
        ],
    },
    Chapter {
        level: "player", place: "Thessaloniki", title: "Side B",
        intro: &[
            (Leon, "Hey. Can you save a cassette player? There is a tape in it. My mother is singing on side B."),
            (You, "The tape has come loose, but it is not torn. That can be mended."),
            (Leon, "I play the accordion here by the harbour. There is one bit of her song that I can not remember."),
        ],
        outro: &[
            (Leon, "That is her. Wait, listen. This is the part!"),
            (You, "She has a beautiful voice. Now I will be humming this all the way."),
            (Leon, "Do that. She learned it from a sailor, far away in the east. Perhaps you will meet that song again."),
        ],
    },
    Chapter {
        level: "tram", place: "Istanbul", title: "The brave driver",
        intro: &[
            (Mira, "Do you mend trams? It is red and it has a tiny driver. Grandpa made it. He drove a real one, up and down our street."),
            (Mira, "The driver fell down. He is very brave, but he has a crack."),
            (You, "A brave driver gets golden glue. Nothing else will do."),
        ],
        outro: &[
            (Mira, "The crack is gold now! He looks like a hero."),
            (You, "The wheels turn as well. Mind the curves."),
            (Mira, "And there is a sticker on it, like on a real one! What if he falls again?"),
            (You, "Then call for me. That is what the sticker is for."),
            (Mira, "Your house has wheels too. Does it also have a brave driver?"),
        ],
    },
    Chapter {
        level: "camera", place: "Cairo", title: "Twenty-four pictures",
        intro: &[
            (Nadia, "Good day. This camera belonged to my father. He photographed the first open air cinema in our city."),
            (Nadia, "The film is still inside. I never dared to open it. You have steadier hands than I do."),
            (You, "I will be careful. The film comes out last and stays in the dark."),
        ],
        outro: &[
            (Nadia, "Click. Just like then."),
            (You, "The roll is safe. Every picture is still on it."),
            (Nadia, "I will have it developed. And one day we will show it on a big screen, under the stars. You are invited."),
        ],
    },
    Chapter {
        level: "console", place: "Mumbai", title: "High score",
        intro: &[
            (Arun, "Hello! Is this the famous van? I am Arun. This purple game console belongs to my sister and me."),
            (Arun, "She moved away last year. Her high score is still on it. I have been trying to beat it ever since."),
            (You, "High scores are safe with me. I only touch the hardware."),
        ],
        outro: &[
            (Arun, "It works! And her score is still there. Good. I mean, bad. No, good."),
            (You, "What is her score?"),
            (Arun, "I will send her a picture. Maybe she will come over for a rematch."),
        ],
    },
    Chapter {
        level: "radio", place: "Himalayas", title: "The evening forecast",
        intro: &[
            (Tashi, "You drove up here in that? Welcome! I am Tashi, I keep the mountain lodge. Tea first, always."),
            (You, "Gladly. What does the radio tell you up here?"),
            (Tashi, "The weather. When it is silent, nobody knows whether to climb or to wait. It has been silent for three days."),
        ],
        outro: &[
            (Tashi, "Clear until Thursday! Do you hear them cheering in the dining room?"),
            (You, "Valves. They need a moment to warm up, like everybody here."),
            (Tashi, "Take the lower road and brake with the engine. And come back when the rhododendrons bloom."),
        ],
    },
    Chapter {
        level: "musicbox", place: "Kyoto", title: "The same song",
        intro: &[
            (Hana, "Good evening. I am Hana, from the tea house. My grandfather was a sailor, and this music box sailed with him."),
            (Hana, "It has not played since he came ashore for good. I would like to know what he listened to."),
            (You, "The spring is tired and the bird has lost its voice. Give me an evening."),
        ],
        outro: &[
            (You, "Wait. I know this song! A friend in Thessaloniki plays it on his accordion."),
            (Hana, "Then it has travelled further than you have. Please, write down his address for me."),
            (Hana, "I will send him a letter. A song should know where it has been."),
        ],
    },
    Chapter {
        level: "watch", place: "Lake Baikal", title: "On time",
        intro: &[
            (Stepan, "Good health to you! Stepan, conductor. Four thousand trips along the lake, and never late. Until this week."),
            (Stepan, "The watch has stopped. My father wore it, and his father too. The train waits for me, and I wait for the watch."),
            (You, "They will tick. Will you hold the lamp for me?"),
        ],
        outro: &[
            (Stepan, "Tick, tick, tick. Like wheels on the rails."),
            (You, "It is right to the second now."),
            (Stepan, "Then I must run, we leave in four minutes! Take the ferry over the ocean, there is work for you there."),
        ],
    },
    Chapter {
        level: "phone", place: "New York", title: "Everyone is invited",
        intro: &[
            (Sam, "Ouch. My phone met the subway rails. The rails won. I am Sam, I deliver parcels."),
            (You, "I have seen worse. The rails usually win."),
            (Sam, "I have friends in half of the world in there. If it wakes up, I can write to all of them for you."),
        ],
        outro: &[
            (Sam, "Alive! Three hundred and twelve messages. All right, one more. What shall I write?"),
            (You, "An evening by the ocean, at the end of the road. A film under the stars. Everyone whose things I have mended is invited."),
            (Sam, "Sent! Oh. A certain Nadia says that she will bring the film."),
        ],
    },
    Chapter {
        level: "telephone", place: "Oaxaca", title: "A long distance call",
        intro: &[
            (Rosa, "Come into the shade, dear! I am Rosa. I used to connect every call in this town, with this very telephone."),
            (You, "And now it is silent?"),
            (Rosa, "Like a fish. And I need it today. Somebody has to ring the harbour and get you a ship back over the ocean."),
        ],
        outro: &[
            (Rosa, "Harbour? This is Rosa. No, I will not hold the line. I have been holding it for thirty years."),
            (You, "I think they understood."),
            (Rosa, "You leave at sunset. They have room for one house on wheels. And for one old lady, I told them."),
        ],
    },
    Chapter {
        level: "projector", place: "Cape Roca, Portugal", title: "The end of the road",
        intro: &[
            (Otto, "There you are! I came by tram, by train and on foot. And I brought the old projector from our depot."),
            (Nadia, "The film is developed. But the projector is not in the mood. Would you?"),
            (You, "Give me some light and a little room."),
            (Mira, "Hurry, it is getting dark!"),
        ],
        outro: &[
            (Nadia, "There is the cinema, and my father waving! And after it I put in all the pictures you sent from the road."),
            (Leon, "Hana and I have practised the song. From the top, and everybody sings."),
            (You, "Lights out, please."),
            (Mira, "Look, there is a little screw on everything we brought!"),
            (Otto, "They say the road ends here. Nonsense. The world is round, and something always breaks."),
            (Mira, "So you will come by again! I will wait at our stop."),
        ],
    },
];
