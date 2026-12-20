The model that covers all of them: a color matrix + offset
The general per-draw color transform is an affine transform in RGB space:

text
c' = M * c + o
where M is a 3×3 (or 4×4 with alpha) matrix and o is an RGB offset. This single form covers:

Tint: M = diag(tint_rgb), o = 0

Opacity: M = diag(1,1,1,opacity) on the alpha row (4×4)

Brighten: M = I, o = add

Contrast: M = k*I, o = 0.5*(1-k) (pivot at 0.5)

Saturation: M = luma_matrix(s) (3×3)

Hue rotate: M = hue_matrix(θ) (3×3)

"More white": M = (1-w)*I, o = w (lerp toward white)

"More black": M = (1-b)*I, o = 0