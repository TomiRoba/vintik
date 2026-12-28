//! The story: a workshop on wheels goes around the world, one customer after the other.

use crate::model::Fault;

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

/// Name of the recording of a line of the conversation `talk`, without folder and ending. The hero has two: f for a woman, m for a man.
pub fn line_id(talk: &str, outro: bool, line: usize, hero: Option<bool>) -> String {
    let part = if outro { "out" } else { "in" };
    let voice = hero.map_or("", |woman| if woman { "-f" } else { "-m" });
    format!("{talk}-{part}-{}{voice}", line + 1)
}

pub struct Chapter {
    pub level: &'static str,
    /// Where the van stops.
    pub place: &'static str,
    pub title: &'static str,
    pub intro: &'static [(Who, &'static str)],
    pub outro: &'static [(Who, &'static str)],
}

/// A conversation at the window: of a chapter, or of a visit between two chapters.
#[derive(Clone, Copy)]
pub struct Meeting {
    /// Its lines are named after this.
    pub id: &'static str,
    pub level: &'static str,
    /// Number of the place where the van stands.
    pub place: usize,
    pub title: &'static str,
    pub intro: &'static [(Who, &'static str)],
    pub outro: &'static [(Who, &'static str)],
}

impl Meeting {
    pub fn chapter(i: usize) -> Meeting {
        let c = &CHAPTERS[i];
        Meeting { id: c.level, level: c.level, place: i, title: c.title, intro: c.intro, outro: c.outro }
    }

    pub fn lines(&self, outro: bool) -> &'static [(Who, &'static str)] {
        if outro { self.outro } else { self.intro }
    }
}

impl Default for Meeting {
    fn default() -> Meeting {
        Meeting::chapter(0)
    }
}

/// Something that happens on the way, before a chapter: a mended thing comes back, or the van breaks down.
pub struct Visit {
    pub talk: Meeting,
    /// Before this chapter.
    pub before: usize,
    /// The house on wheels itself needs a repair.
    pub van: bool,
    pub faults: &'static [(&'static str, Fault)],
    /// The last line of the introduction when the hero remembers the paint, `{}` is its colour, and when there is none.
    pub memory: Option<[&'static str; 2]>,
}

/// A postcard that waits when the van arrives. It tells how one repair has helped somebody else.
pub struct Letter {
    pub before: usize,
    pub from: Who,
    /// The place in the picture.
    pub place: usize,
    pub text: &'static str,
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
            (Tashi, "And after the weather comes music. Somebody is playing the accordion, from a harbour far away."),
            (You, "That is Leon, and the song of his mother! I mended his cassette player."),
            (Tashi, "Then the whole lodge thanks you twice. Take the lower road and brake with the engine. And come back when the rhododendrons bloom."),
        ],
    },
    Chapter {
        level: "musicbox", place: "Kyoto", title: "The same song",
        intro: &[
            (Hana, "Good evening. I am Hana, from the tea house. My grandfather was a sailor, and this music box sailed with him."),
            (Hana, "A postcard came before you did. A tram driver from Vienna writes to every town on your way, so that nobody is afraid of a house on wheels."),
            (You, "That can only be Otto. I will give the shelf a polish in his honour."),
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

pub const VISITS: &[Visit] = &[
    Visit {
        before: 2, van: true, memory: None,
        faults: &[("bulb", Fault::Worn), ("lens", Fault::Cracked), ("socket", Fault::Joint), ("fuse", Fault::Worn), ("knob", Fault::Dry)],
        talk: Meeting {
            id: "van-light", level: "headlamp", place: 1, title: "Blind in one eye",
            intro: &[
                (You, "Stop, stop. Half of the road has just gone dark."),
                (You, "It is our headlamp. First something clicked in there, and now it is silent. I had better put my ear to it."),
            ],
            outro: &[
                (You, "There. Both eyes are open again."),
                (You, "My grandmother used to say: first mend what carries you. She did not mean the headlamp, but it fits."),
            ],
        },
    },
    Visit {
        before: 5, van: false,
        memory: Some(["The guarantee does not mention camels, but it does not rule them out either. And look, the {} paint has not got a scratch!", "The guarantee does not mention camels, but it does not rule them out either. And look, the little screw has not got a scratch!"]),
        faults: &[("lens", Fault::Cracked), ("bulb", Fault::Worn), ("reflector", Fault::Cracked), ("handle", Fault::Worn), ("button", Fault::Dry)],
        talk: Meeting {
            id: "lantern-back", level: "lantern", place: 4, title: "The camel",
            intro: &[
                (Otto, "It is me! My first holiday in forty years. I wanted to see something that is older than my tram."),
                (You, "Otto! And is the lantern well?"),
                (Otto, "It was dark inside the pyramid, and it shone like a star. Then I put it down outside, just for a moment. And a camel sat on it."),
                (You, ""),
            ],
            outro: &[
                (Otto, "Good as new, for the second time! What do I owe you?"),
                (You, "Nothing. That is what the little screw is for."),
                (Otto, "The camel says sorry. Nadia has taken a picture of the two of us, for Mrs. Varga."),
            ],
        },
    },
    Visit {
        before: 6, van: true, memory: None,
        faults: &[("igniter", Fault::Joint), ("burner", Fault::Worn), ("brick", Fault::Cracked), ("fan", Fault::Dry), ("pipe", Fault::Hole)],
        talk: Meeting {
            id: "van-stove", level: "stove", place: 6, title: "Cold feet",
            intro: &[
                (You, "Brr. The stove has gone out, and the cat has moved into my sleeping bag."),
                (You, "There is snow up here. Without the stove I will have to serve the tea in slices."),
            ],
            outro: &[
                (You, "It crackles again! And there comes the cat, as if nothing had happened."),
                (You, "Now the mountains may come."),
            ],
        },
    },
    Visit {
        before: 9, van: false,
        memory: Some(["Jam, of all things. At least the {} paint is not afraid of it!", "Jam, of all things. At least our sticker is not afraid of it!"]),
        faults: &[("roller", Fault::Dry), ("key2", Fault::Dry), ("cassette", Fault::Slack), ("belt", Fault::Worn), ("door", Fault::Dirty)],
        talk: Meeting {
            id: "player-back", level: "player", place: 8, title: "Raspberry jam",
            intro: &[
                (Leon, "Hey! Hana has written to me. I am on my way to her, by train, with the accordion on my knees."),
                (Leon, "But an old lady in my compartment thought that my cassette player looked hungry. She fed it. With raspberry jam."),
                (You, ""),
            ],
            outro: &[
                (Leon, "Side B, and not a crackle! It only smells of summer a little."),
                (You, "Keep it away from pancakes. And give my love to Hana."),
                (Leon, "I will. You are going to hear us both, I promise."),
            ],
        },
    },
    Visit {
        before: 10, van: false,
        memory: Some(["Then we will put him back on the rails. And the {} paint is still holding!", "Then we will put him back on the rails. And our sticker is still holding!"]),
        faults: &[("driver", Fault::Cracked), ("roof", Fault::Cracked), ("lamp1", Fault::Worn), ("bumper", Fault::Cracked), ("motor", Fault::Dry)],
        talk: Meeting {
            id: "tram-back", level: "tram", place: 9, title: "Stairs are not rails",
            intro: &[
                (Sam, "Parcel for a house on wheels! From Istanbul, sent by Mira. There is a letter with it, shall I read it out?"),
                (Sam, "The brave driver wanted to go down the stairs. But stairs are not rails. He is still brave. The tram is not quite whole."),
                (You, ""),
            ],
            outro: &[
                (Sam, "Look at him grin! May I drive him to the post office myself?"),
                (You, "Mind the curves. And write on it: no stairs."),
                (Sam, "Express to Istanbul. Mira will have him the day after tomorrow!"),
            ],
        },
    },
    Visit {
        before: 11, van: true, memory: None,
        faults: &[("tube", Fault::Hole), ("tyre", Fault::Hole), ("bearing", Fault::Dry), ("valve", Fault::Worn), ("spring", Fault::Slipped)],
        talk: Meeting {
            id: "van-wheel", level: "wheel", place: 10, title: "The shortcut",
            intro: &[
                (You, "Psss. That was no snake, that was our wheel."),
                (Rosa, "I told you, dear, the shortcut belongs to the cactuses. And the ship sails at sunset!"),
                (You, "Then hold your parasol over me. I will hurry."),
            ],
            outro: &[
                (Rosa, "Round again! In my day we would have put a telephone book under it and driven on."),
                (You, "The big one or the small one?"),
                (Rosa, "Drive, dear. Drive."),
            ],
        },
    },
];

pub const LETTERS: &[Letter] = &[
    Letter { before: 2, from: Varga, place: 1, text: "Now that the clock rings again, I ring Otto up at five to seven every morning. His tram has not been late once. We talk about you a lot." },
    Letter { before: 3, from: Leon, place: 2, text: "I found the missing bit of the song! I have played it for the harbour radio. They say that on a clear night it can be heard as far as the mountains." },
    Letter { before: 4, from: Mira, place: 3, text: "I drew the brave driver for Otto. He put the picture up in his real tram. Now my driver drives two trams!" },
    Letter { before: 5, from: Nadia, place: 4, text: "The first picture from the mended camera is Otto and the camel. Mrs. Varga has hung it up next to her clock. She says that the camel looks like her old boss." },
    Letter { before: 6, from: Arun, place: 5, text: "I sent my sister a picture of the score. She answered with one word: rematch! She lives in New York now. I have posted the game to her." },
    Letter { before: 7, from: Tashi, place: 6, text: "The radio warned of a storm over the big lake. I rang the railway there in time. The train waited at the station, and everybody stayed warm." },
    Letter { before: 8, from: Hana, place: 7, text: "I have written to Leon, as you told me. He has packed the accordion and is looking for a train. I am dusting the music box every day." },
    Letter { before: 9, from: Stepan, place: 8, text: "A young man with an accordion had to catch the ship to Kyoto. Thanks to the watch we were there on the minute. He played all the way!" },
    Letter { before: 10, from: Sam, place: 9, text: "My phone lives, so I found the address: one game from Mumbai, fifth floor, no lift. The lady shouted: Arun! And then she beat the score." },
    Letter { before: 11, from: Rosa, place: 10, text: "Dear Mrs. Varga says hello. I put a call through to her from the harbour, just to try the telephone. We talked for an hour. She is coming to your evening!" },
];

/// What happens on the way to a chapter. Those who have seen the end meet everybody they have missed.
pub fn due(chapter: usize, seen: impl Fn(&str) -> bool) -> Option<usize> {
    VISITS.iter().position(|v| (v.before == chapter || chapter >= CHAPTERS.len()) && !seen(v.talk.id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::levels;

    #[test]
    fn visits_and_postcards_fit_into_the_journey() {
        for v in VISITS {
            let t = &v.talk;
            let level = levels::ALL[levels::index(t.level).expect(t.level)]();
            for (id, f) in v.faults {
                assert!(level.parts.iter().any(|p| p.id == *id && p.can.contains(f)), "{}: {id} can not be {f:?}", t.id);
            }
            // The words of the hero change with what is remembered.
            assert_eq!(v.memory.is_some(), t.intro.iter().any(|l| l.1.is_empty()), "{}", t.id);
            assert_eq!(v.van, !CHAPTERS.iter().any(|c| c.level == t.level), "{}", t.id);
            // A thing comes back some chapters after it was mended.
            assert!(v.van || CHAPTERS.iter().position(|c| c.level == t.level).is_some_and(|c| c + 3 <= v.before), "{}", t.id);
            assert!((60.0..240.0).contains(&crate::repair::effort(&level, v.faults)), "{}", t.id);
        }
        for l in LETTERS {
            assert!(l.place < l.before && l.before < CHAPTERS.len());
            assert!(CHAPTERS[l.place].intro.iter().any(|t| t.0 == l.from), "{:?} does not live there", l.from);
        }
        // The end brings everything that was missed.
        assert_eq!(due(12, |id| id == "van-light"), Some(1));
        assert_eq!(due(2, |_| true), None);
        assert_eq!(due(3, |_| false), None);
    }
}
