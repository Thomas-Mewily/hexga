
ZST struct are like extensible module by user :

struct Draw;

Draw.fill_background(Color::RED);
Draw.draw_triangle();

They also keep the code coherent.


On top of the clean and extensible module, it also make it possible to impl trait that use &self / &mut self regularly, same API, generic friendly, so it's cool

They can also be used as singleton.