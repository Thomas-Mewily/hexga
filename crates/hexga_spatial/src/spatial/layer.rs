//! Spatial worlds with a movable origin, and stacks of such worlds.
use super::*;

/// A spatial world whose rectangles are stored in local coordinates.
/// Moving the layer changes its world origin without updating its entities or index.
#[derive(Clone, Debug)]
pub struct SpatialLayer<S, P, const N: usize, Policy = SpatialPolicyDefault> {
    world: SpatialWorld<S, Policy>,
    origin: Vector<P, N>,
}

impl<S, P, const N: usize, Policy> SpatialLayer<S, P, N, Policy>
where
    P: Number,
{
    pub fn new(world: SpatialWorld<S, Policy>) -> Self {
        Self { world, origin: Vector::ZERO }
    }

    pub fn with_origin(world: SpatialWorld<S, Policy>, origin: Vector<P, N>) -> Self {
        Self { world, origin }
    }

    /// The underlying world, whose rectangles use local coordinates.
    pub fn world(&self) -> &SpatialWorld<S, Policy> {
        &self.world
    }

    /// The underlying world, whose rectangles use local coordinates.
    pub fn world_mut(&mut self) -> &mut SpatialWorld<S, Policy> {
        &mut self.world
    }

    pub fn origin(&self) -> Vector<P, N> {
        self.origin
    }

    pub fn set_origin(&mut self, origin: Vector<P, N>) {
        self.origin = origin;
    }

    pub fn translate(&mut self, delta: Vector<P, N>) {
        self.origin += delta;
    }

    pub fn to_world(&self, rect: RectOf<P, N>) -> RectOf<P, N> {
        RectOf::new(rect.pos + self.origin, rect.size)
    }

    pub fn to_local(&self, rect: RectOf<P, N>) -> RectOf<P, N> {
        RectOf::new(rect.pos - self.origin, rect.size)
    }

    /// Returns the local world and its world-space origin.
    pub fn into_parts(self) -> (SpatialWorld<S, Policy>, Vector<P, N>) {
        (self.world, self.origin)
    }
}

impl<E, P, const N: usize, A, Policy> SpatialLayer<SpatialOf<E, P, N, A>, P, N, Policy>
where
    P: Number,
    A: SpatialAcceleration,
    Policy: SpatialPolicy<SpatialOf<E, P, N, A>, Key = SpatialID<E, P, N>, Value = E, Hitbox = RectOf<P, N>>,
{
    /// Insert at a world-space rectangle; the policy sees local coordinates.
    pub fn insert(&mut self, rect: RectOf<P, N>, value: E) -> Result<SpatialID<E, P, N>, (Policy::Error, E)> {
        self.world.insert(self.to_local(rect), value)
    }

    pub fn move_to(&mut self, id: SpatialID<E, P, N>, rect: RectOf<P, N>) -> Result<(), Policy::Error> {
        self.world.move_to(id, self.to_local(rect))
    }

    pub fn remove(&mut self, id: SpatialID<E, P, N>) -> Result<E, Policy::Error> {
        self.world.remove(id)
    }

    pub fn rect(&self, id: SpatialID<E, P, N>) -> Option<RectOf<P, N>> {
        self.world.rect(id).map(|rect| self.to_world(rect))
    }

    /// Entries have local rectangles; use `to_world(entry.bounding_box())` when drawing.
    pub fn query_point(&self, point: Vector<P, N>) -> SpatialEntitiesIter<'_, E, P, N, Generation, GenVecOf<SpatialEntity<E, P, N>>> {
        self.world.query_point(point - self.origin)
    }

    /// Entries have local rectangles; use `to_world(entry.bounding_box())` when drawing.
    pub fn query_rect(&self, rect: RectOf<P, N>) -> SpatialEntitiesIter<'_, E, P, N, Generation, GenVecOf<SpatialEntity<E, P, N>>> {
        let mut view = self.world.view();
        view.crop(self.to_local(rect));
        view.into_iter()
    }
}

/// Any number of layers with the same coordinate system and world type.
#[derive(Clone, Debug, Default)]
pub struct SpatialStack<S, P, const N: usize, Policy = SpatialPolicyDefault> {
    layers: Vec<SpatialLayer<S, P, N, Policy>>,
}

impl<S, P, const N: usize, Policy> SpatialStack<S, P, N, Policy>
where
    P: Number,
{
    pub fn new() -> Self {
        Self { layers: Vec::new() }
    }

    pub fn push(&mut self, layer: SpatialLayer<S, P, N, Policy>) -> usize {
        let index = self.layers.len();
        self.layers.push(layer);
        index
    }

    pub fn layers(&self) -> &[SpatialLayer<S, P, N, Policy>] {
        &self.layers
    }

    pub fn layer(&self, index: usize) -> Option<&SpatialLayer<S, P, N, Policy>> {
        self.layers.get(index)
    }

    pub fn layer_mut(&mut self, index: usize) -> Option<&mut SpatialLayer<S, P, N, Policy>> {
        self.layers.get_mut(index)
    }

    pub fn remove(&mut self, index: usize) -> Option<SpatialLayer<S, P, N, Policy>> {
        if index < self.layers.len() {
            Some(self.layers.remove(index))
        } else {
            None
        }
    }

    pub fn translate_layer(&mut self, index: usize, delta: Vector<P, N>) -> bool {
        if let Some(layer) = self.layer_mut(index) {
            layer.translate(delta);
            true
        } else {
            false
        }
    }

    pub fn translate(&mut self, delta: Vector<P, N>) {
        for layer in &mut self.layers {
            layer.translate(delta);
        }
    }
}

impl<E, P, const N: usize, A, Policy> SpatialStack<SpatialOf<E, P, N, A>, P, N, Policy>
where
    P: Number,
    A: SpatialAcceleration,
    Policy: SpatialPolicy<SpatialOf<E, P, N, A>, Key = SpatialID<E, P, N>, Value = E, Hitbox = RectOf<P, N>>,
{
    /// Finds entities in every layer, in layer order. Entry rectangles are local to their layer.
    pub fn query_point(&self, point: Vector<P, N>) -> impl Iterator<Item = (usize, SpatialEntryRef<'_, SpatialID<E, P, N>, E, RectOf<P, N>, P, N>)> + '_ {
        self.layers
            .iter()
            .enumerate()
            .flat_map(move |(index, layer)| layer.query_point(point).map(move |entry| (index, entry)))
    }

    /// Finds entities in every layer, in layer order. Entry rectangles are local to their layer.
    pub fn query_rect(&self, rect: RectOf<P, N>) -> impl Iterator<Item = (usize, SpatialEntryRef<'_, SpatialID<E, P, N>, E, RectOf<P, N>, P, N>)> + '_ {
        self.layers
            .iter()
            .enumerate()
            .flat_map(move |(index, layer)| layer.query_rect(rect).map(move |entry| (index, entry)))
    }
}

/// One integer tile layer and one floating entity layer. Each has its own policy and index.
/// `translate` moves both origins together, without moving their local entities.
#[derive(Clone, Debug)]
pub struct SpatialIntFloatWorld<
    Tile,
    Entity,
    const N: usize,
    I = int,
    F = float,
    IA = SpatialAccelerationDefault,
    FA = SpatialAccelerationDefault,
    IP = SpatialPolicyDefault,
    FP = SpatialPolicyDefault,
> where
    I: Integer,
    F: Float,
    IA: SpatialAcceleration,
    FA: SpatialAcceleration,
{
    integer: SpatialLayer<SpatialOf<Tile, I, N, IA>, I, N, IP>,
    float: SpatialLayer<SpatialOf<Entity, F, N, FA>, F, N, FP>,
}

impl<Tile, Entity, const N: usize, I, F, IA, FA, IP, FP> SpatialIntFloatWorld<Tile, Entity, N, I, F, IA, FA, IP, FP>
where
    I: Integer,
    F: Float,
    IA: SpatialAcceleration,
    FA: SpatialAcceleration,
{
    pub fn new(integer: SpatialLayer<SpatialOf<Tile, I, N, IA>, I, N, IP>, float: SpatialLayer<SpatialOf<Entity, F, N, FA>, F, N, FP>) -> Self {
        Self { integer, float }
    }

    pub fn integer(&self) -> &SpatialLayer<SpatialOf<Tile, I, N, IA>, I, N, IP> {
        &self.integer
    }

    pub fn integer_mut(&mut self) -> &mut SpatialLayer<SpatialOf<Tile, I, N, IA>, I, N, IP> {
        &mut self.integer
    }

    pub fn float(&self) -> &SpatialLayer<SpatialOf<Entity, F, N, FA>, F, N, FP> {
        &self.float
    }

    pub fn float_mut(&mut self) -> &mut SpatialLayer<SpatialOf<Entity, F, N, FA>, F, N, FP> {
        &mut self.float
    }

    /// The two deltas describe the same world displacement in their respective precisions.
    pub fn translate(&mut self, integer_delta: Vector<I, N>, float_delta: Vector<F, N>) {
        self.integer.translate(integer_delta);
        self.float.translate(float_delta);
    }

    /// Moves both layers by the same integer displacement, converting it for the float layer.
    pub fn translate_integer(&mut self, delta: Vector<I, N>)
    where
        Vector<I, N>: CastInto<Vector<F, N>>,
    {
        self.translate(delta, delta.cast_into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stack_moves_layers_independently_and_together() {
        type World = SpatialWorld<SpatialInt<char, 2>>;
        let mut stack = SpatialStack::<SpatialInt<char, 2>, int, 2>::new();
        let first = stack.push(SpatialLayer::new(World::new(SpatialInt::new(), SpatialPolicyDefault)));
        let second = stack.push(SpatialLayer::new(World::new(SpatialInt::new(), SpatialPolicyDefault)));
        let id = stack.layer_mut(first).unwrap().insert(rect2i(1, 2, 1, 1), 'a').unwrap();
        stack.layer_mut(second).unwrap().insert(rect2i(1, 2, 1, 1), 'b').unwrap();

        assert!(stack.translate_layer(first, vec2i(3, 0)));
        assert_eq!(stack.layer(first).unwrap().rect(id), Some(rect2i(4, 2, 1, 1)));
        assert_eq!(stack.layer(first).unwrap().query_point(vec2i(4, 2)).count(), 1);
        assert_eq!(stack.layer(first).unwrap().query_rect(rect2i(1, 2, 1, 1)).count(), 0);
        assert_eq!(stack.layer(second).unwrap().query_point(vec2i(1, 2)).count(), 1);
        assert_eq!(stack.query_point(vec2i(1, 2)).map(|(layer, _)| layer).collect::<Vec<_>>(), [second]);

        stack.translate(vec2i(0, 5));
        assert_eq!(stack.layer(first).unwrap().rect(id), Some(rect2i(4, 7, 1, 1)));
        assert_eq!(stack.layer(second).unwrap().query_point(vec2i(1, 7)).count(), 1);
        assert_eq!(stack.query_rect(rect2i(0, 7, 5, 1)).count(), 2);
        assert_eq!(stack.layer(first).unwrap().world().rect(id), Some(rect2i(1, 2, 1, 1)));
    }

    #[test]
    fn composite_moves_both_precision_layers_and_still_moves_entities() {
        type Tiles = SpatialOf<char, i64, 2, SpatialHashGrid<4>>;
        type Actors = SpatialOf<&'static str, f64, 2, SpatialTreeBi>;
        let mut world = SpatialIntFloatWorld::new(
            SpatialLayer::new(SpatialWorld::new(Tiles::new(), SpatialPolicyNoOverlap)),
            SpatialLayer::new(SpatialWorld::new(Actors::new(), SpatialPolicyDefault)),
        );
        let tile = world.integer_mut().insert(RectOf::new(Vector2::new(0, 0), Vector2::new(1, 1)), 'T').unwrap();
        let actor = world
            .float_mut()
            .insert(RectOf::new(Vector2::new(0., 0.), Vector2::new(0.5, 0.5)), "player")
            .unwrap();
        world.translate(Vector2::new(5, 2), Vector2::new(5., 2.));

        assert_eq!(world.integer().rect(tile).unwrap().pos, Vector2::new(5, 2));
        assert_eq!(world.integer().query_point(Vector2::new(5, 2)).count(), 1);
        assert!(world.integer_mut().insert(RectOf::new(Vector2::new(5, 2), Vector2::new(1, 1)), 'X').is_err());
        assert_eq!(world.float().query_point(Vector2::new(5.25, 2.25)).count(), 1);
        world
            .float_mut()
            .move_to(actor, RectOf::new(Vector2::new(6., 2.), Vector2::new(0.5, 0.5)))
            .unwrap();
        assert_eq!(world.float().query_point(Vector2::new(5.25, 2.25)).count(), 0);
        assert_eq!(world.float().rect(actor).unwrap().pos, Vector2::new(6., 2.));
    }
}
