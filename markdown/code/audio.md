audio

singleton zst named Audio.
Should be easy iterate over current sound, pause/unpause them

When playing a sound, you get back an handle to the played sound. (sound should be stored inside a genvec, with a limited number of max sound ?)

with that handle it should be possible to cancel the sound at anytime (and how to cancel : instantly, face out...) and also edit some property.

Should be possible to delay when a sound is played (max 60s ? same for animation, be possible to delay when an animation is played?)
when playing. Should also be able to delay an existing playing sound

support basic effect, 
- slow/fast/speed, 
- volume (on top of the volume for the category)
- pause
- looping (yes/no),
- fade in/out
- Pan
- Pitch

also support composition, SoundPack, similar to animation (they got name, possibility to randomise, to aloc locallize with the date, ), name, like creatin a music composed of


global volume supporting

(use bit_flags)

- Master

#[bit_index(u8)]
enum SoundCategory
{
    Music,
    Effect, 
    Interface,
    Ambiance, //ex:wind, crowd...
    Dialogue,
    Voice, // Player voice chat ?
    System, // From the OS/Memory Warning... 
}

a sound belong to a single SoundCategory (not bitflags)



# Not to do / Draft (ignore it)
- Foreground vs background (audio, can be played in background)


set_wet(0.4)

- also store an u32 for the GroupID (exposed to the user) ?
