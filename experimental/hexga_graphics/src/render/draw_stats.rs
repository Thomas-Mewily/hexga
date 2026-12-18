use super::*;

/// What draw calls draw: how many there are, their vertices and indices, how many shaders, textures and targets they use, and
/// how often these change (see [`GetDrawStats::draw_stats`]).
///
/// Each change of a parameter of the draw calls ([`DrawParam`]: the shader, the textures, the target...) starts a new draw call:
/// fewer draw calls is faster.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct DrawStats {
    /// The draw calls, the clears of a target included.
    pub draw_calls: usize,
    /// The draw calls of a retained mesh (see [`MeshRenderer::draw_mesh`]).
    pub mesh_draws: usize,
    /// The clears of a target (see [`ClearRenderTarget::clear_target`]).
    pub clears: usize,
    /// The vertices added in immediate mode: sent to the gpu with the frame.
    pub vertices: usize,
    /// The indices added in immediate mode.
    pub indices: usize,
    /// The vertices of the retained meshes drawn: already on the gpu.
    pub mesh_vertices: usize,
    /// The indices of the retained meshes drawn.
    pub mesh_indices: usize,
    /// The different shaders used: the default one counts as one.
    pub shaders: usize,
    /// How many times the shader or its parameters change from a draw call to the next one.
    pub shader_changes: usize,
    /// The different sets of textures used.
    pub textures: usize,
    /// How many times the textures change from a draw call to the next one.
    pub texture_changes: usize,
    /// The different targets drawn on: the window counts as one.
    pub targets: usize,
    /// How many times the target changes from a draw call to the next one.
    pub target_changes: usize,
}

impl DrawStats {
    /// Nothing drawn.
    pub const ZERO: Self = Self {
        draw_calls: 0,
        mesh_draws: 0,
        clears: 0,
        vertices: 0,
        indices: 0,
        mesh_vertices: 0,
        mesh_indices: 0,
        shaders: 0,
        shader_changes: 0,
        textures: 0,
        texture_changes: 0,
        targets: 0,
        target_changes: 0,
    };

    /// The vertices drawn: added in immediate mode, and the ones of the meshes.
    pub fn total_vertices(&self) -> usize {
        self.vertices + self.mesh_vertices
    }

    /// The indices drawn: added in immediate mode, and the ones of the meshes.
    pub fn total_indices(&self) -> usize {
        self.indices + self.mesh_indices
    }

    /// The triangles drawn: 3 indices each.
    pub fn triangles(&self) -> usize {
        self.total_indices() / 3
    }

    /// The most of each count, ex: the busiest frame of a second.
    pub fn max(self, other: Self) -> Self {
        let max = Ord::max;
        Self {
            draw_calls: max(self.draw_calls, other.draw_calls),
            mesh_draws: max(self.mesh_draws, other.mesh_draws),
            clears: max(self.clears, other.clears),
            vertices: max(self.vertices, other.vertices),
            indices: max(self.indices, other.indices),
            mesh_vertices: max(self.mesh_vertices, other.mesh_vertices),
            mesh_indices: max(self.mesh_indices, other.mesh_indices),
            shaders: max(self.shaders, other.shaders),
            shader_changes: max(self.shader_changes, other.shader_changes),
            textures: max(self.textures, other.textures),
            texture_changes: max(self.texture_changes, other.texture_changes),
            targets: max(self.targets, other.targets),
            target_changes: max(self.target_changes, other.target_changes),
        }
    }
}

/// The [`DrawStats`] of what was drawn: for a renderer, the draw calls of the current frame so far.
pub trait GetDrawStats {
    fn draw_stats(&self) -> DrawStats;
}

impl<F: Float, const N: usize> GetDrawStats for ImmediateRender<F, N> {
    fn draw_stats(&self) -> DrawStats {
        DrawStats::from_draw_calls(&self.draw_call)
    }
}
/// The draw calls of the current frame so far.
impl<F: Float, const N: usize> GetDrawStats for ImmediateRenderBuilder<F, N> {
    fn draw_stats(&self) -> DrawStats {
        self.render.draw_stats()
    }
}
impl<F: Float, const N: usize> GetDrawStats for [DrawCall<F, N>] {
    fn draw_stats(&self) -> DrawStats {
        DrawStats::from_draw_calls(self)
    }
}

impl DrawStats {
    fn from_draw_calls<F: Float, const N: usize>(draw_calls: &[DrawCall<F, N>]) -> Self {
        /// Adds the value to the different ones: there are few, a list is enough.
        fn insert<'a, T: PartialEq>(values: &mut Vec<&'a T>, value: &'a T) {
            if !values.iter().any(|known| *known == value) {
                values.push(value);
            }
        }
        let mut stats = Self::default();
        let (mut shaders, mut textures, mut targets) = (Vec::new(), Vec::new(), Vec::new());
        let mut previous: Option<&DrawParam<F>> = None;
        for call in draw_calls {
            stats.draw_calls += 1;
            match &call.geometry {
                DrawGeometry::Immediate(immediate) => {
                    stats.vertices += immediate.vertices.end - immediate.vertices.start;
                    stats.indices += immediate.indices.end - immediate.indices.start;
                }
                DrawGeometry::Retain(mesh) => {
                    stats.mesh_draws += 1;
                    stats.mesh_vertices += mesh.vertices.len();
                    stats.mesh_indices += mesh.indices.len();
                }
                DrawGeometry::Clear(_) => stats.clears += 1,
            }
            insert(&mut targets, &call.target);
            if let Some(previous) = previous {
                stats.target_changes += usize::from(previous.target != call.target);
            }
            // A clear uses no shader and no texture.
            if matches!(call.geometry, DrawGeometry::Clear(_)) {
                continue;
            }
            insert(&mut shaders, &call.shader);
            insert(&mut textures, &call.textures);
            if let Some(previous) = previous {
                stats.shader_changes += usize::from(previous.shader != call.shader || previous.shader_params != call.shader_params);
                stats.texture_changes += usize::from(previous.textures != call.textures);
            }
            previous = Some(&call.param);
        }
        stats.shaders = shaders.len();
        stats.textures = textures.len();
        stats.targets = targets.len();
        stats
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_the_draw_calls_and_what_changes() {
        let mut builder = ImmediateRenderBuilder::<float>::default();
        let triangle = |builder: &mut ImmediateRenderBuilder<float>| {
            builder.geometry_indexed(&[Vertex::default(), Vertex::default(), Vertex::default()], &[0, 1, 2]);
        };
        triangle(&mut builder);
        triangle(&mut builder);
        builder.set_shader_params([GVec4::ONE, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO]);
        triangle(&mut builder);

        let stats = builder.render.draw_stats();
        assert_eq!((stats.draw_calls, stats.vertices, stats.indices, stats.triangles()), (2, 9, 9, 3));
        assert_eq!((stats.shaders, stats.shader_changes, stats.textures, stats.texture_changes), (1, 1, 1, 0));
        assert_eq!((stats.targets, stats.target_changes, stats.mesh_draws, stats.clears), (1, 0, 0, 0));
        assert_eq!(DrawStats::default().max(stats), stats);
    }
}
