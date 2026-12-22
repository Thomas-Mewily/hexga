//! Trajectories joined at their ends: a network with branches and junctions ([`TrajectoryNetwork`]), gone along by a
//! [`NetworkCursor`], to a target by the shortest way ([`NetworkDistances`]).
use super::*;

/// A node of a [`TrajectoryNetwork`]: where its edges start and end (a junction, a dead end...).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct NodeId(pub usize);

/// An edge of a [`TrajectoryNetwork`]: a trajectory from a node to another one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct EdgeId(pub usize);

/// An edge gone along one way: from its `from` node to its `to` node (`forward`), or back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct NetworkWay {
    pub edge: EdgeId,
    pub forward: bool,
}
impl NetworkWay {
    pub const fn new(edge: EdgeId, forward: bool) -> Self {
        Self { edge, forward }
    }
    /// The same edge, the other way.
    pub const fn reversed(self) -> Self {
        Self { edge: self.edge, forward: !self.forward }
    }
}

/// A point of a [`TrajectoryNetwork`]: on an edge, at a distance from its `from` node.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct NetworkPos<T = float> {
    pub edge: EdgeId,
    pub distance: T,
}
impl<T> NetworkPos<T> {
    pub const fn new(edge: EdgeId, distance: T) -> Self {
        Self { edge, distance }
    }
}

/// Where a cursor goes on at a node by default ([`TrajectoryNetwork::next_way`]): on the edge `to`, when it arrives from
/// the edge `from`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct NetworkSwitch {
    /// `None`: from any edge without a switch of its own.
    pub from: Option<EdgeId>,
    pub to: EdgeId,
}

/// A node of a [`TrajectoryNetwork`]: its position (the ends of its edges), and where the cursors go on from it by default.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct NetworkNode<T = float, const N: usize = 2> {
    pub pos: Vector<T, N>,
    pub switches: Vec<NetworkSwitch>,
}

/// An edge of a [`TrajectoryNetwork`]: a trajectory from the node `from` to the node `to` (its first point on the first one,
/// its last point on the other one).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct NetworkEdge<T = float, const N: usize = 2> {
    pub from: NodeId,
    pub to: NodeId,
    pub trajectory: Trajectory<T, N>,
    /// Only gone along from `from` to `to`.
    pub one_way: bool,
}

/// The closest point of a [`TrajectoryNetwork`] to a position: [`TrajectoryNetwork::nearest`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NetworkNearest<T = float, const N: usize = 2> {
    pub pos: NetworkPos<T>,
    pub sample: TrajectorySample<T, N>,
    /// From the position.
    pub distance_to: T,
}

/// Trajectories joined at their ends ([`NetworkEdge`]), at nodes ([`NetworkNode`]): a node with more than 2 edges is a
/// junction, where the trajectory branches. Two edges can cross without a node: they aren't joined there.
///
/// At a junction, a cursor goes on where the switches of the node say ([`Self::set_switch`]), depending on the edge it comes
/// from: see [`Self::next_way`]. [`NetworkDistances`] finds the shortest way to a point of the network.
///
/// ```
/// use hexga_math::prelude::*;
/// use hexga_trajectory::prelude::*;
///
/// // A Y: from the bottom, it branches to the left and to the right.
/// let mut network = TrajectoryNetwork::new();
/// let (bottom, middle) = (network.add_node(vec2(0., -1.)), network.add_node(vec2(0., 0.)));
/// let (left, right) = (network.add_node(vec2(-1., 1.)), network.add_node(vec2(1., 1.)));
/// let trunk = network.connect(bottom, middle);
/// network.connect(middle, left);
/// let to_right = network.connect(middle, right);
/// // Coming from the bottom, it goes on to the right.
/// network.set_switch(middle, Some(trunk), to_right);
///
/// let mut cursor = NetworkCursor::new(NetworkPos::new(trunk, 0.), true);
/// cursor.advance(&network, 1.5);
/// assert_eq!(cursor.pos.edge, to_right);
/// ```
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TrajectoryNetwork<T = float, const N: usize = 2> {
    nodes: Vec<NetworkNode<T, N>>,
    edges: Vec<NetworkEdge<T, N>>,
}

impl<T, const N: usize> Default for TrajectoryNetwork<T, N> {
    fn default() -> Self {
        Self { nodes: Vec::new(), edges: Vec::new() }
    }
}

impl<T, const N: usize> TrajectoryNetwork<T, N> {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn nodes(&self) -> &[NetworkNode<T, N>] {
        &self.nodes
    }
    pub fn edges(&self) -> &[NetworkEdge<T, N>] {
        &self.edges
    }
    pub fn node(&self, node: NodeId) -> &NetworkNode<T, N> {
        &self.nodes[node.0]
    }
    pub fn edge(&self, edge: EdgeId) -> &NetworkEdge<T, N> {
        &self.edges[edge.0]
    }
    pub fn node_ids(&self) -> impl Iterator<Item = NodeId> + use<T, N> {
        (0..self.nodes.len()).map(NodeId)
    }
    pub fn edge_ids(&self) -> impl Iterator<Item = EdgeId> + use<T, N> {
        (0..self.edges.len()).map(EdgeId)
    }

    /// Only gone along from its `from` node to its `to` node.
    pub fn set_one_way(&mut self, edge: EdgeId, one_way: bool) -> &mut Self {
        self.edges[edge.0].one_way = one_way;
        self
    }
    /// At `node`, coming from the edge `from` (`None`: from any edge without a switch of its own), a cursor goes on along
    /// the edge `to` by default: see [`Self::next_way`]. Replaces the switch of `from`.
    pub fn set_switch(&mut self, node: NodeId, from: Option<EdgeId>, to: EdgeId) -> &mut Self {
        let switches = &mut self.nodes[node.0].switches;
        switches.retain(|switch| switch.from != from);
        switches.push(NetworkSwitch { from, to });
        self
    }
    /// Removes the switch of `node` for the edge `from`.
    pub fn remove_switch(&mut self, node: NodeId, from: Option<EdgeId>) -> &mut Self {
        self.nodes[node.0].switches.retain(|switch| switch.from != from);
        self
    }
    /// Where the cursors go on at `node` coming from the edge `from` by default: its switch (or the one for any edge).
    pub fn switch(&self, node: NodeId, from: Option<EdgeId>) -> Option<EdgeId> {
        let switches = &self.nodes[node.0].switches;
        switches.iter().find(|switch| from.is_some() && switch.from == from).or_else(|| switches.iter().find(|switch| switch.from.is_none())).map(|switch| switch.to)
    }

    /// The node a way starts from.
    pub fn way_start(&self, way: NetworkWay) -> NodeId {
        let edge = &self.edges[way.edge.0];
        if way.forward { edge.from } else { edge.to }
    }
    /// The node a way arrives at.
    pub fn way_end(&self, way: NetworkWay) -> NodeId {
        self.way_start(way.reversed())
    }
    /// The way can be gone along: not backward on a one way edge.
    pub fn can_go(&self, way: NetworkWay) -> bool {
        way.forward || !self.edges[way.edge.0].one_way
    }
    /// The ways that leave `node` (the ones that can be gone along).
    pub fn ways_from(&self, node: NodeId) -> impl Iterator<Item = NetworkWay> + '_ {
        self.edges.iter().enumerate().flat_map(move |(i, edge)| {
            let forward = (edge.from == node).then_some(NetworkWay::new(EdgeId(i), true));
            let backward = (edge.to == node && !edge.one_way).then_some(NetworkWay::new(EdgeId(i), false));
            forward.into_iter().chain(backward)
        })
    }
    /// The way a cursor goes on along at `node`, arriving by the edge `arrived` (`None`: from nowhere):
    ///
    /// 1. the switch of the node for this edge, else the one for any edge, unless it goes back along this edge
    ///    ([`Self::set_switch`]). A switch to a way that can't be gone along (a one way) is skipped;
    /// 2. without one, the only way that leaves the node, other than going back (the node of a curve cut in two);
    /// 3. else none: the cursor stops (a dead end, a junction without a switch).
    pub fn next_way(&self, node: NodeId, arrived: Option<EdgeId>) -> Option<NetworkWay> {
        let switches = &self.nodes[node.0].switches;
        let leaving = |edge: EdgeId| {
            let way = NetworkWay::new(edge, self.edges[edge.0].from == node);
            (self.way_start(way) == node && self.can_go(way)).then_some(way)
        };
        let own = arrived.and_then(|arrived| switches.iter().find(|switch| switch.from == Some(arrived))).and_then(|switch| leaving(switch.to));
        let any = || switches.iter().filter(|switch| switch.from.is_none() && Some(switch.to) != arrived).find_map(|switch| leaving(switch.to));
        if let Some(way) = own.or_else(any) {
            return Some(way);
        }
        let mut others = self.ways_from(node).filter(|way| Some(way.edge) != arrived);
        match (others.next(), others.next()) {
            (Some(way), None) => Some(way),
            _ => None,
        }
    }
}

impl<T: Float, const N: usize> TrajectoryNetwork<T, N> {
    /// A node at `pos`, without edge yet.
    pub fn add_node(&mut self, pos: Vector<T, N>) -> NodeId {
        self.nodes.push(NetworkNode { pos, switches: Vec::new() });
        NodeId(self.nodes.len() - 1)
    }
    /// A straight edge from `from` to `to`.
    pub fn connect(&mut self, from: NodeId, to: NodeId) -> EdgeId {
        self.connect_through(from, to, [], TrajectoryInterpolation::Linear)
    }
    /// An edge from `from` to `to` through the points `via`, joined by `interpolation`.
    pub fn connect_through(&mut self, from: NodeId, to: NodeId, via: impl IntoIterator<Item = Vector<T, N>>, interpolation: TrajectoryInterpolation) -> EdgeId {
        let (start, end) = (self.nodes[from.0].pos, self.nodes[to.0].pos);
        let trajectory = Trajectory::from_points(std::iter::once(start).chain(via).chain(std::iter::once(end))).with_interpolation(interpolation);
        self.connect_with(from, to, trajectory)
    }
    /// An edge from `from` to `to` along `trajectory`: its ends should be on the nodes (gone along once, see
    /// [`ITrajectory::lap_sample`]).
    pub fn connect_with(&mut self, from: NodeId, to: NodeId, trajectory: Trajectory<T, N>) -> EdgeId {
        self.edges.push(NetworkEdge { from, to, trajectory, one_way: false });
        EdgeId(self.edges.len() - 1)
    }
    /// Moves a node, with the ends of its edges.
    pub fn move_node(&mut self, node: NodeId, pos: Vector<T, N>) -> &mut Self {
        self.nodes[node.0].pos = pos;
        for edge in &mut self.edges {
            let (from, to) = (edge.from == node, edge.to == node);
            if !from && !to {
                continue;
            }
            let points = edge.trajectory.points_mut();
            if let (true, Some(first)) = (from, points.first_mut()) {
                first.pos = pos;
            }
            if let (true, Some(last)) = (to, points.last_mut()) {
                last.pos = pos;
            }
        }
        self
    }

    /// The length of an edge.
    pub fn length(&self, edge: EdgeId) -> T {
        self.edges[edge.0].trajectory.lap_length()
    }
    /// The point at `pos`, going from the `from` node of its edge to its `to` node.
    pub fn sample(&self, pos: NetworkPos<T>) -> TrajectorySample<T, N> {
        self.edges[pos.edge.0].trajectory.lap_sample(pos.distance)
    }
    /// The closest point of the network to `pos`. `None` without edge.
    pub fn nearest(&self, pos: Vector<T, N>) -> Option<NetworkNearest<T, N>> {
        let mut best: Option<NetworkNearest<T, N>> = None;
        for (i, edge) in self.edges.iter().enumerate() {
            let nearest = edge.trajectory.lap_nearest(pos);
            if best.is_none_or(|best| nearest.distance_to < best.distance_to) {
                best = Some(NetworkNearest { pos: NetworkPos::new(EdgeId(i), nearest.sample.distance), sample: nearest.sample, distance_to: nearest.distance_to });
            }
        }
        best
    }
}

/// A point of a [`TrajectoryNetwork`] going one way: a train, a car, a creature... It doesn't hold the network: it is given
/// to each call.
///
/// At the end of its edge, it goes on along the way the network gives ([`TrajectoryNetwork::next_way`]), or the one a
/// function chooses ([`Self::advance_with`]); toward a target, along the shortest way ([`Self::move_toward`]).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct NetworkCursor<T = float> {
    pub pos: NetworkPos<T>,
    /// Going from the `from` node of its edge to its `to` node.
    pub forward: bool,
}

impl<T: Float> NetworkCursor<T> {
    /// The most edges gone along by one call (edges of length zero could loop forever).
    pub const MAX_EDGES: usize = 1024;

    pub const fn new(pos: NetworkPos<T>, forward: bool) -> Self {
        Self { pos, forward }
    }
    /// The way it goes along.
    pub fn way(&self) -> NetworkWay {
        NetworkWay::new(self.pos.edge, self.forward)
    }
    /// Its point, its tangent the way it goes.
    pub fn sample<const N: usize>(&self, network: &TrajectoryNetwork<T, N>) -> TrajectorySample<T, N> {
        let mut sample = network.sample(self.pos);
        if !self.forward {
            sample.tangent = -sample.tangent;
        }
        sample
    }
    pub fn pos_in<const N: usize>(&self, network: &TrajectoryNetwork<T, N>) -> Vector<T, N> {
        network.sample(self.pos).pos
    }
    /// How far the node it goes to is.
    pub fn left<const N: usize>(&self, network: &TrajectoryNetwork<T, N>) -> T {
        if self.forward { network.length(self.pos.edge) - self.pos.distance } else { self.pos.distance }
    }

    /// Moves of `step` along its way, going on at the nodes along [`TrajectoryNetwork::next_way`]. Returns what is left of
    /// `step` when it stops (a dead end, a junction without a switch).
    pub fn advance<const N: usize>(&mut self, network: &TrajectoryNetwork<T, N>, step: T) -> T {
        self.advance_with(network, step, |node, arrived| network.next_way(node, Some(arrived.edge)))
    }
    /// Moves of `step` along its way. At a node, `choose` gives the way it goes on along, from the node and the way it
    /// arrived by: `None` (or a way that doesn't leave the node) stops it. Returns what is left of `step` when it stops.
    pub fn advance_with<const N: usize>(&mut self, network: &TrajectoryNetwork<T, N>, step: T, mut choose: impl FnMut(NodeId, NetworkWay) -> Option<NetworkWay>) -> T {
        let mut step = step.max_partial(T::ZERO);
        for _ in 0..Self::MAX_EDGES {
            let left = self.left(network);
            if step <= left {
                self.go(network, step);
                return T::ZERO;
            }
            self.go(network, left);
            step = step - left;
            let node = network.way_end(self.way());
            match choose(node, self.way()) {
                Some(way) if network.way_start(way) == node && network.can_go(way) => self.enter(network, way),
                _ => return step,
            }
        }
        step
    }
    /// Moves of `step` toward the target of `distances` (see [`NetworkDistances::update`]), along the shortest way. `true` when
    /// it is on it.
    pub fn move_toward<const N: usize>(&mut self, network: &TrajectoryNetwork<T, N>, distances: &NetworkDistances<T>, step: T) -> bool {
        let Some(target) = distances.target else {
            return false;
        };
        let mut step = step.max_partial(T::ZERO);
        for _ in 0..Self::MAX_EDGES {
            let edge = network.edge(self.pos.edge);
            let (length, distance) = (network.length(self.pos.edge), self.pos.distance);
            // On the edge of the target, toward it.
            let direct = match target.edge == self.pos.edge {
                true if target.distance >= distance => Some((target.distance - distance, true)),
                true if !edge.one_way => Some((distance - target.distance, false)),
                _ => None,
            };
            // Through a node: its own way first (a tie doesn't turn it back).
            let through = |forward: bool| {
                let way = NetworkWay::new(self.pos.edge, forward);
                let left = if forward { length - distance } else { distance };
                network.can_go(way).then(|| distances.node(network.way_end(way)).map(|rest| left + rest)).flatten()
            };
            let (ahead, behind) = (through(self.forward), through(!self.forward));
            let turn = match (ahead, behind) {
                (Some(ahead), Some(behind)) => behind < ahead,
                (None, Some(_)) => true,
                _ => false,
            };
            let best = if turn { behind.map(|cost| (cost, !self.forward)) } else { ahead.map(|cost| (cost, self.forward)) };
            match (direct, best) {
                (Some((cost, forward)), best) if best.is_none_or(|(best, _)| cost <= best) => {
                    self.forward = forward;
                    if step >= cost {
                        self.pos.distance = target.distance;
                        return true;
                    }
                    self.go(network, step);
                    return false;
                }
                (_, Some((_, forward))) => {
                    self.forward = forward;
                    let left = self.left(network);
                    if step < left {
                        self.go(network, step);
                        return false;
                    }
                    self.go(network, left);
                    step = step - left;
                    // The best way from the node.
                    let node = network.way_end(self.way());
                    let toward = |way: NetworkWay| match way.edge == target.edge {
                        true if way.forward => Some(target.distance),
                        true => Some(network.length(way.edge) - target.distance),
                        false => distances.node(network.way_end(way)).map(|rest| network.length(way.edge) + rest),
                    };
                    let next = network.ways_from(node).filter_map(|way| toward(way).map(|cost| (way, cost))).fold(None, |best: Option<(NetworkWay, T)>, (way, cost)| match best {
                        Some((_, best_cost)) if best_cost <= cost => best,
                        _ => Some((way, cost)),
                    });
                    match next {
                        Some((way, _)) => self.enter(network, way),
                        None => return false,
                    }
                }
                _ => return false,
            }
        }
        false
    }

    /// Moves of `step` along its edge, the way it goes (at most to its end).
    fn go<const N: usize>(&mut self, network: &TrajectoryNetwork<T, N>, step: T) {
        let length = network.length(self.pos.edge);
        let distance = if self.forward { self.pos.distance + step } else { self.pos.distance - step };
        self.pos.distance = distance.max_partial(T::ZERO).min_partial(length);
    }
    /// At the start of `way`.
    fn enter<const N: usize>(&mut self, network: &TrajectoryNetwork<T, N>, way: NetworkWay) {
        let distance = if way.forward { T::ZERO } else { network.length(way.edge) };
        *self = Self::new(NetworkPos::new(way.edge, distance), way.forward);
    }
}

/// Ways of a [`TrajectoryNetwork`] one after the other: a trajectory ([`ITrajectory`]) through its junctions. To bend a texture
/// across them, to place a train behind a cursor (along the ways it went along), to draw a text along a route...
///
/// Two ways that don't join (the end of one isn't the start of the next one) are joined by a jump
/// ([`ITrajectory::next_jump`]).
///
/// ```ignore
/// let ways = [NetworkWay::new(trunk, true), NetworkWay::new(to_right, true)];
/// DrawAlong::new(NetworkPath::new(&network, &ways), 1., vec2(0.8, 0.1)).with_texture(&rock).draw();
/// ```
#[derive(Debug)]
pub struct NetworkPath<'a, T = float, const N: usize = 2> {
    pub network: &'a TrajectoryNetwork<T, N>,
    pub ways: &'a [NetworkWay],
}
impl<T, const N: usize> Clone for NetworkPath<'_, T, N> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T, const N: usize> Copy for NetworkPath<'_, T, N> {}

impl<'a, T, const N: usize> NetworkPath<'a, T, N> {
    pub const fn new(network: &'a TrajectoryNetwork<T, N>, ways: &'a [NetworkWay]) -> Self {
        Self { network, ways }
    }
}

impl<T: Float, const N: usize> ITrajectory<T, N> for NetworkPath<'_, T, N> {
    fn lap_length(&self) -> T {
        self.ways.iter().fold(T::ZERO, |length, way| length + self.network.length(way.edge))
    }
    fn lap_sample(&self, distance: T) -> TrajectorySample<T, N> {
        let distance = distance.max_partial(T::ZERO).min_partial(self.lap_length());
        let mut start = T::ZERO;
        for (i, way) in self.ways.iter().enumerate() {
            let length = self.network.length(way.edge);
            if distance <= start + length || i + 1 == self.ways.len() {
                let along = (distance - start).max_partial(T::ZERO).min_partial(length);
                let mut sample = self.network.sample(NetworkPos::new(way.edge, if way.forward { along } else { length - along }));
                if !way.forward {
                    sample.tangent = -sample.tangent;
                }
                sample.distance = distance;
                return sample;
            }
            start = start + length;
        }
        TrajectorySample { distance, pos: Vector::ZERO, tangent: Vector::ZERO }
    }
    fn next_jump(&self, distance: T) -> Option<T> {
        let mut end = T::ZERO;
        for pair in self.ways.windows(2) {
            end = end + self.network.length(pair[0].edge);
            if end > distance && self.network.way_end(pair[0]) != self.network.way_start(pair[1]) {
                return Some(end);
            }
        }
        None
    }
}

/// How far each node of a [`TrajectoryNetwork`] is from a target, along it (the one ways only gone along their way): to go
/// there by the shortest way ([`NetworkCursor::move_toward`]).
///
/// Keep it to update it each time the target moves: its memory is kept.
///
/// ```ignore
/// let mut distances = NetworkDistances::new();
/// // Each frame:
/// distances.update(&network, network.nearest(mouse).unwrap().pos);
/// for mover in &mut movers {
///     mover.move_toward(&network, &distances, speed * dt);
/// }
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NetworkDistances<T = float> {
    target: Option<NetworkPos<T>>,
    /// `None`: the target can't be reached from the node.
    nodes: Vec<Option<T>>,
    done: Vec<bool>,
}

impl<T: Float> NetworkDistances<T> {
    pub fn new() -> Self {
        Self { target: None, nodes: Vec::new(), done: Vec::new() }
    }
    /// The distances to `target` in `network`.
    pub fn to<const N: usize>(network: &TrajectoryNetwork<T, N>, target: NetworkPos<T>) -> Self {
        let mut distances = Self::new();
        distances.update(network, target);
        distances
    }
    pub fn target(&self) -> Option<NetworkPos<T>> {
        self.target
    }
    /// How far the target is from `node`, along the network. `None`: it can't be reached from it.
    pub fn node(&self, node: NodeId) -> Option<T> {
        self.nodes.get(node.0).copied().flatten()
    }
    /// How far the target is from `pos`, along the network.
    pub fn at<const N: usize>(&self, network: &TrajectoryNetwork<T, N>, pos: NetworkPos<T>) -> Option<T> {
        let target = self.target?;
        let edge = network.edge(pos.edge);
        let direct = match target.edge == pos.edge {
            true if target.distance >= pos.distance => Some(target.distance - pos.distance),
            true if !edge.one_way => Some(pos.distance - target.distance),
            _ => None,
        };
        let ahead = self.node(edge.to).map(|rest| network.length(pos.edge) - pos.distance + rest);
        let behind = if edge.one_way { None } else { self.node(edge.from).map(|rest| pos.distance + rest) };
        [direct, ahead, behind].into_iter().flatten().fold(None, |best: Option<T>, cost| Some(best.map_or(cost, |best| best.min_partial(cost))))
    }

    /// The distances to `target`, from every node (Dijkstra, backward from the target).
    pub fn update<const N: usize>(&mut self, network: &TrajectoryNetwork<T, N>, target: NetworkPos<T>) {
        let count = network.nodes().len();
        self.target = Some(target);
        self.nodes.clear();
        self.nodes.resize(count, None);
        self.done.clear();
        self.done.resize(count, false);
        let reach = |nodes: &mut Vec<Option<T>>, node: NodeId, cost: T| {
            let current = &mut nodes[node.0];
            if current.is_none_or(|current| cost < current) {
                *current = Some(cost);
            }
        };
        // From the ends of the edge of the target: forward from its start, backward from its end.
        let edge = network.edge(target.edge);
        reach(&mut self.nodes, edge.from, target.distance);
        if !edge.one_way {
            reach(&mut self.nodes, edge.to, network.length(target.edge) - target.distance);
        }
        loop {
            // The closest node not done yet.
            let next = (0..count).filter(|&i| !self.done[i]).filter_map(|i| self.nodes[i].map(|cost| (i, cost))).fold(None, |best: Option<(usize, T)>, (i, cost)| match best {
                Some((_, best_cost)) if best_cost <= cost => best,
                _ => Some((i, cost)),
            });
            let Some((node, cost)) = next else {
                break;
            };
            self.done[node] = true;
            // The nodes that arrive at it by an edge.
            for (i, edge) in network.edges().iter().enumerate() {
                let length = network.length(EdgeId(i));
                if edge.to.0 == node {
                    reach(&mut self.nodes, edge.from, cost + length);
                }
                if edge.from.0 == node && !edge.one_way {
                    reach(&mut self.nodes, edge.to, cost + length);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A square of 4 nodes (1 unit each side), and a tail from the bottom right corner to the right.
    fn square() -> (TrajectoryNetwork, [NodeId; 5], [EdgeId; 5]) {
        let mut network = TrajectoryNetwork::new();
        let nodes = [vec2(0., 0.), vec2(1., 0.), vec2(1., 1.), vec2(0., 1.), vec2(3., 0.)].map(|pos| network.add_node(pos));
        let edges = [(0, 1), (1, 2), (2, 3), (3, 0), (1, 4)].map(|(a, b)| network.connect(nodes[a], nodes[b]));
        (network, nodes, edges)
    }

    #[test]
    fn a_cursor_goes_on_along_the_only_way_and_stops_at_a_junction() {
        let (network, nodes, edges) = square();
        // From the top: through the top left corner (2 edges), then down to the bottom left corner.
        let mut cursor = NetworkCursor::new(NetworkPos::new(edges[2], 0.), true);
        assert_eq!(cursor.advance(&network, 1.5), 0.);
        assert_eq!((cursor.pos.edge, cursor.pos.distance), (edges[3], 0.5));
        // Then along the bottom, to the bottom right corner: a junction without a switch, it stops there.
        assert_eq!(cursor.advance(&network, 2.), 0.5);
        assert_eq!(network.way_end(cursor.way()), nodes[1]);
    }

    #[test]
    fn a_switch_chooses_the_way_depending_on_where_it_comes_from() {
        let (mut network, nodes, edges) = square();
        network.set_switch(nodes[1], Some(edges[0]), edges[4]);
        network.set_switch(nodes[1], None, edges[1]);
        assert_eq!(network.next_way(nodes[1], Some(edges[0])), Some(NetworkWay::new(edges[4], true)));
        // From the tail (backward), the switch for any edge.
        assert_eq!(network.next_way(nodes[1], Some(edges[4])), Some(NetworkWay::new(edges[1], true)));
        let mut cursor = NetworkCursor::new(NetworkPos::new(edges[0], 0.), true);
        cursor.advance(&network, 2.);
        assert_eq!((cursor.pos.edge, cursor.pos.distance), (edges[4], 1.));
    }

    #[test]
    fn the_distances_follow_the_shortest_way_and_the_one_ways() {
        let (mut network, nodes, edges) = square();
        let target = NetworkPos::new(edges[4], 1.);
        let distances = NetworkDistances::to(&network, target);
        assert_eq!(distances.node(nodes[1]), Some(1.));
        assert_eq!(distances.node(nodes[0]), Some(2.));
        assert_eq!(distances.node(nodes[3]), Some(3.));
        // The right side one way, going up: from the top right corner, the long way around.
        network.set_one_way(edges[1], true);
        let distances = NetworkDistances::to(&network, target);
        assert_eq!(distances.node(nodes[2]), Some(4.));
        assert_eq!(distances.at(&network, NetworkPos::new(edges[2], 0.5)), Some(3.5));
    }

    #[test]
    fn a_cursor_reaches_the_target_by_the_shortest_way() {
        let (network, _, edges) = square();
        let distances = NetworkDistances::to(&network, NetworkPos::new(edges[4], 1.));
        // From the middle of the left side, going up: it turns back, goes along the bottom, then the tail.
        let mut cursor = NetworkCursor::new(NetworkPos::new(edges[3], 0.5), false);
        assert!(!cursor.move_toward(&network, &distances, 1.));
        assert_eq!((cursor.pos.edge, cursor.pos.distance), (edges[0], 0.5));
        assert!(cursor.move_toward(&network, &distances, 2.));
        assert_eq!((cursor.pos.edge, cursor.pos.distance), (edges[4], 1.));
    }

    #[test]
    fn a_path_goes_through_the_junctions() {
        let (network, _, edges) = square();
        // Down the left side, then along the bottom, then the tail.
        let ways = [NetworkWay::new(edges[3], true), NetworkWay::new(edges[0], true), NetworkWay::new(edges[4], true)];
        let path = NetworkPath::new(&network, &ways);
        assert_eq!(path.lap_length(), 4.);
        assert_eq!(path.pos_at(0.5), vec2(0., 0.5));
        assert_eq!(path.tangent_at(0.5), vec2(0., -1.));
        assert_eq!(path.pos_at(1.5), vec2(0.5, 0.));
        assert_eq!(path.pos_at(3.), vec2(2., 0.));
        assert_eq!(path.next_jump(0.), None);
        // Backward: the other way, its tangent too.
        let ways = [NetworkWay::new(edges[0], false), NetworkWay::new(edges[3], false)];
        let path = NetworkPath::new(&network, &ways);
        assert_eq!((path.pos_at(0.25), path.tangent_at(0.25)), (vec2(0.75, 0.), vec2(-1., 0.)));
        assert_eq!((path.pos_at(1.5), path.tangent_at(1.5)), (vec2(0., 0.5), vec2(0., 1.)));
        // Not joined: a jump.
        let ways = [NetworkWay::new(edges[3], false), NetworkWay::new(edges[4], true)];
        assert_eq!(NetworkPath::new(&network, &ways).next_jump(0.), Some(1.));
    }

    #[test]
    #[cfg(feature = "serde")]
    fn a_network_is_saved_and_read_again() {
        let (mut network, nodes, edges) = square();
        network.set_switch(nodes[1], Some(edges[0]), edges[4]).set_one_way(edges[4], true);
        let text = ron::to_string(&network).unwrap();
        let read: TrajectoryNetwork = ron::from_str(&text).unwrap();
        assert_eq!(read, network);
    }

    #[test]
    fn the_nearest_point_and_moved_nodes() {
        let (mut network, nodes, edges) = square();
        let nearest = network.nearest(vec2(2., 0.3)).unwrap();
        assert_eq!(nearest.pos.edge, edges[4]);
        assert!((nearest.pos.distance - 1.).abs() < 1e-3);
        network.move_node(nodes[4], vec2(1., -2.));
        assert!((network.length(edges[4]) - 2.).abs() < 1e-5);
    }
}
