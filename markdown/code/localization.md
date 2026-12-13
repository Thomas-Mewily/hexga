
Mke a crate hexga_locale. Should expose api for: 
- language and region, locale and the current used one (can be changed). (can use up to 3 local/region at the same time: {primary, secondary, and ???} , ideal to learn multiple language at the same time).
- Read the supported local from a file, if it don't exist create it with.). 
- expose dummy flags for country is set (if an cfg flags is set. not set by default) 

Singleton ZST named Locale for that. 




Make a new crate hexga_localization

Possible to localize somethings (asset (of any kind)) depending on:

- randomly: if multiple of them exist, pick one randomly with some width
    - expose some policy about random (pure random, bag system (to see them all)...)
- depend on the locale /country. some stuff should be 
- depend on the date/periode of the years (use can define it's own time period/range, like say winter in december, or every 8h-10h (range) (evening), or every 8h-10h (range) inside a time periode. it is recommanded to use a periode key /name instead of hardcoding every periode per asset.)


Should also be possible to make somethings like

I'm making a bunch of custom sprite for halloween: 2026, 2027, 2028...
But then I stop the dev of the game. for next halloween 2029, because there is no halloween 2029 sprite, pick a random one among the previous halloween spetialization (try to use the same one for everyplayer: ie, use the same one/version for every person)





singleton Zst

return &'str


~~Make another crate hexga_translation that depend on it. 

hexga_translation is used for translating: can load translation from file, get(return optional) or get a translation (get????: get or unwrap or custom error value cloned)~~ not needed because hexga_localization already do it ?

Factorize the translation logic with the the rest, try to keep a code generic/re usable.