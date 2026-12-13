

the engine texture are natively supporting atlas (Texture are already grouped/atlased, unlike GpuTexture).

Right now there is Image (cpu) / Texture (gpu) (and also GpuImage, inbetween).





move easing module to a new crate hexga_easing (to keep it outside hexga_animation)

pub struct Animation<T, S = SerdeAnimation> {
    pub animation: AnimationModel<T, S>,
    pub player: AnimationPlayer,
}
=>

pub struct Animation<T, P, M> // idk if more generic type are needed
    where 
    P: IAnimationPlayer<T>,
    M: IAnimationModel<T>,
{
    pub animation: M,
    pub player: P,
}

make the animation type generic with some trait IAnimationModel. (impl it for Arc, Rc, ... Asset, File...)

Here is the goal: 

AnimationModel should expose a policy about how to get the value_at (returned by cloning it/not by ref anymore? Or just Get + custom guard).

Policy for the animation can be: Nearest (current behavior. You can rename it), Lerp (lerp between current and next. Should also support easing fn for the lerping.), and also, Bezier (using the prev/next if it exist to compute a smooth stuff) ?


Put everythings related to animation inside a animation module.

IAnimationModel trait is used for a **single** animation.

IAnimationModel trait should support default policy type/struct for how it's stored like
- gif, 
- Rectangles animation (inside *the same* ITexture) (for serialization, I guess use 2 file: the texture, and the rectangle data)
- Aseprite (single animation?)
- Animation every every frame have it's rectangle but also it's own + ITexture
- Mp4,
- some enum for all of the above (AnimationTexture?).
- animation pack : a specific animation inside an animation pack.



(ITexture is a trait for Texture like, should be able to display a subrect of the texture ?)

Animation are super generic (can work with color, point, will also support DrawX struct latter like DrawQuad...)




finally make an trait IAnimationModels/more like an animation pack. Animation Pack (named Animations) store multiple animation (singular/single one) model. 
Each animation model inside got a name. It support composition to create new sequential animation composed of existing animation, and can refernce other animation with their name.
an animation instance can also support multiple animations, and one will be picked randomely (weight of each animation to be selected randomly can be changed. 
An animation pack can be loading recursively from a folder. (it is closely tie to asset)
.
Also include a mecanism for time based animation and calendar. Should support custom date/day, date/day range (and also sub hour range), or text referencing those periode (that way animation don't hardcode a specific periode)
Ex: for "xmas" or "halloween" use should be able to make custom animation. A game with a city with where the image change depending on the time (night, morning...) could also be possible while keeping this simple animation.

A new singleton calendar need to be created I guess ?
)

I'm really picky/want good and simple design how this is stored in the filesystem, evetn too i'm not sure how. (ex: loading an animation from a gif then saving should save it back to gif, preserving the original form how it was stored)

You can make new crate if needed, update the engine... Make trait to share behavior, and prefer trait impl over self impl.


update an animation and displaying it are 2 different stuff.
updating an animation consumming the dt, and returning the unused dt (or zero).

animation to one animation from another one can have optional transition
when setting/transitionning to new animation.



the animation player is also generic.
Can support: 
- single animation player + pausing inside a single struct (the pause field is part of it, but not stackable.)

- a NonEmptyStack of animation player (when the first one finish, pop it) (this allow interruption inside an animation, playing a temporary animation before returning to the old one)
+ NonEmptyVecDeque (sequential animation, not stored inside the model but inside the instance. This allow animation buffering)

+ make some example about it inside hexga_animation using hexga_engine.
You can edit hexga_engine api for a better way to display texture.

Try to use as much as existing hexga trait (especially Load and Save)














struct Transformed<T,V>
{
    transform: T,
    value: v,
}

Can be used for the animation with transform2D. Especially centering animation/scaling/rotating...

should also be possible to use percentage for centering.
(ie I want an exmaple with mouse cursor where the sprite is centered at the middle)