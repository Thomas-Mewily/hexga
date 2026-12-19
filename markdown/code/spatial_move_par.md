spatial grid iter par:
peut bouger les entité dans leur bounding box (doit définir une vitesse max)
à la fin de la frame, les entité trop proche de leur bord de la bounding box sont déplacé et ré insérer.
peut itérer en parralèle comme ça :)

permet de déplacer plusieurs entité en parralèlle.
move/ré inserer que les entités proche du bord de la boundign leur bord à la fin.
=> ne permets pas de tester des collisions avec les autres entités.

DirtyFlags si entité trop proche du bord


comment itérer



fn iter_move_par(max_distance: T)



max hitbox size ? + Itérer comme dans Noita sur des rectangles éloignés d'une distance de la hitbox max * 2 pour éviter tout recouvrement. 