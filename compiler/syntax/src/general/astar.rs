use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashMap},
    hash::Hash,
};

pub struct AStar<S, C> {
    pub state: S,
    pub cost: C,
    pub predecessor: Option<usize>,
}

struct QueueEntry<C> {
    node_id: usize,
    estimated_total: C,
}

impl<C: Ord> PartialEq for QueueEntry<C> {
    fn eq(&self, other: &Self) -> bool {
        self.estimated_total == other.estimated_total
    }
}

impl<C: Ord> Eq for QueueEntry<C> {}

impl<C: Ord> PartialOrd for QueueEntry<C> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<C: Ord> Ord for QueueEntry<C> {
    fn cmp(&self, other: &Self) -> Ordering {
        other.estimated_total.cmp(&self.estimated_total)
    }
}

pub struct AStarSearch<S, C> {
    pub nodes: Vec<AStar<S, C>>,
}

impl<S, C> AStarSearch<S, C>
where
    S: Clone + Eq + Hash,
    C: Copy + Ord + Default + std::ops::Add<Output = C>,
{
    pub fn search<Successors, Goal, Heuristic>(
        start: S,
        mut successors: Successors,
        mut is_goal: Goal,
        mut heuristic: Heuristic,
    ) -> Option<Self>
    where
        Successors: FnMut(&S) -> Vec<(S, C)>,
        Goal: FnMut(&S) -> bool,
        Heuristic: FnMut(&S) -> C,
    {
        let mut nodes = vec![AStar {
            state: start.clone(),
            cost: C::default(),
            predecessor: None,
        }];

        let mut open = BinaryHeap::new();
        let mut best_cost = HashMap::new();

        best_cost.insert(start.clone(), C::default());

        open.push(QueueEntry {
            node_id: 0,
            estimated_total: heuristic(&start),
        });

        while let Some(entry) = open.pop() {
            let node = &nodes[entry.node_id];

            if best_cost.get(&node.state) != Some(&node.cost) {
                continue;
            }

            if is_goal(&node.state) {
                return Some(Self { nodes });
            }

            let current_state = node.state.clone();
            let current_cost = node.cost;

            for (next_state, transition_cost) in successors(&current_state) {
                let next_cost = current_cost + transition_cost;
                if best_cost
                    .get(&next_state)
                    .is_some_and(|&known| known <= next_cost)
                {
                    continue;
                }

                best_cost.insert(next_state.clone(), next_cost);

                let node_id = nodes.len();

                nodes.push(AStar {
                    state: next_state.clone(),
                    cost: next_cost,
                    predecessor: Some(entry.node_id),
                });

                open.push(QueueEntry {
                    node_id,
                    estimated_total: next_cost + heuristic(&next_state),
                });
            }
        }

        None
    }

    pub fn path(&self, mut node_id: usize) -> Vec<&AStar<S, C>> {
        let mut path = Vec::new();

        loop {
            let node = &self.nodes[node_id];
            path.push(node);

            match node.predecessor {
                Some(previous) => node_id = previous,
                None => break,
            }
        }

        path.reverse();
        path
    }
}
