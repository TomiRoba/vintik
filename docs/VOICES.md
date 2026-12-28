# Recording the voices

Every line of the story can have a recording. A line without one is only shown as text, so voices can be added one by one.

1. Print the script with the file name of every line:

   ```
   cargo run -p repair-desktop -- --lines ru
   ```

2. Save the recordings as Ogg Vorbis (mono, 32 to 48 kHz, no silence at the start) under `android/assets/voice/<language>/`:

   ```
   android/assets/voice/ru/lantern-in-1.ogg      Otto, first line before chapter one
   android/assets/voice/ru/lantern-in-4-f.ogg    the hero as a woman
   android/assets/voice/ru/lantern-in-4-m.ogg    the hero as a man
   ```

3. Build the package. The game plays the file when the line appears, and turns the music down meanwhile.

## Who speaks

| Person | Voice |
| --- | --- |
| You | A woman and a man, about 30, warm and calm, a little amused. The player chooses one of them in the settings |
| Otto, tram driver | A man over 60, low and slightly hoarse, unhurried |
| Mrs. Varga | A woman over 70, precise and dignified, dry humour |
| Mira | A girl of about 8, quick and curious |
| Leon | A man of about 35, soft and thoughtful |
| Sam | A young person of about 20, energetic, talks fast |
| Nadia | A woman of about 45, warm, thoughtful |
| Arun | A boy of about 14, eager, a little breathless |
| Tashi | A man of about 50, cheerful, in no hurry |
| Hana | A woman of about 30, quiet and clear |
| Stepan, conductor | A man over 55, solemn, proud of his timetable |
| Rosa | A woman over 70, lively, used to giving orders on the phone |

Only use recordings whose license allows publishing them under the license of this project, and never imitate the voice of a real person without their permission.
