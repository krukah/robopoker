use mccfr::units::*;
use mccfr::*;

/// Local accumulators over a frozen view: an info set reads as the view has it until the first
/// write, which starts from there.
pub struct Overlay<V>
where
    V: Profile + Copy,
{
    view: V,
    local: FxHashMap<InfoOf<V>, Table<EdgeOf<V>>>,
    t: usize,
}

impl<V> From<V> for Overlay<V>
where
    V: Profile + Copy,
{
    fn from(view: V) -> Self {
        Self {
            view,
            local: FxHashMap::default(),
            t: 0,
        }
    }
}

impl<V> CfrSpec for Overlay<V>
where
    V: Profile + Copy,
{
    type F = V::F;
}

impl<V> Storage for Overlay<V>
where
    V: Profile + Copy,
{
    fn mut_weight(&mut self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> &mut Mass {
        self.encounter(info, edge).weight_mut()
    }

    fn mut_regret(&mut self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> &mut Accrual {
        self.encounter(info, edge).regret_mut()
    }

    fn mut_payoff(&mut self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> &mut Utility {
        self.encounter(info, edge).payoff_mut()
    }

    fn mut_visits(&mut self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> &mut u64 {
        self.encounter(info, edge).visits_mut()
    }
}

impl<V> Profile for Overlay<V>
where
    V: Profile + Copy,
{
    fn t(&self) -> usize {
        self.t
    }

    fn cum_weight(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> Mass {
        self.cell(info, edge)
            .map_or_else(|| self.view().cum_weight(info, edge), Encounter::weight)
    }

    /// Regret, so that a short solve samples the strategy it is evaluating, but with half the
    /// draws at least kept on the line that was really played.
    fn sampling_mass(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> Mass {
        let mass = Mass::from(self.regret(info, edge));
        if info.public().observed().as_ref() == Some(edge) {
            mass.max(
                info.menu()
                    .filter(|other| other != edge)
                    .map(|ref other| Mass::from(self.regret(info, other)))
                    .sum(),
            )
        } else {
            mass
        }
    }

    fn cum_regret(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> Accrual {
        self.cell(info, edge)
            .map_or_else(|| self.view().cum_regret(info, edge), Encounter::regret)
    }

    fn cum_payoff(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> Utility {
        self.cell(info, edge)
            .map_or_else(|| self.view().cum_payoff(info, edge), Encounter::payoff)
    }

    fn cum_visits(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> u64 {
        self.cell(info, edge)
            .map_or_else(|| self.view().cum_visits(info, edge), Encounter::visits)
    }

    fn sum_regret(&self) -> Utility {
        self.local()
            .values()
            .flat_map(Table::encounters)
            .map(|e| e.regret().max(0.))
            .sum::<Accrual>() as Utility
            / self.t().max(1) as Utility
    }
}

impl<V> Clock for Overlay<V>
where
    V: Profile + Clock + Copy,
{
    fn increment(&mut self) {
        *self.t_mut() += 1;
    }

    fn temperature(&self) -> Entropy {
        self.view().temperature()
    }

    fn smoothing(&self) -> Energy {
        self.view().smoothing()
    }

    fn curiosity(&self) -> Probability {
        self.view().curiosity()
    }
}

impl<V> Overlay<V>
where
    V: Profile + Copy,
{
    pub fn view(&self) -> V {
        self.view
    }

    /// Folds a batch in with one lookup per info set, where the default takes several per edge.
    pub fn absorb<R, W>(&mut self, updates: &Batch<V::F>)
    where
        R: RegretSchedule,
        W: WeightSchedule,
    {
        let epoch = self.t();
        updates.grouped().chunk_by(|a, b| a.info() == b.info()).for_each(|run| {
            let table = self.table(run[0].info());
            let shard = Shard::new(*run[0].info(), std::mem::take(table), run);
            *table = shard.fold::<R, W>(epoch).into_table();
        });
    }

    fn local(&self) -> &FxHashMap<InfoOf<V>, Table<EdgeOf<V>>> {
        &self.local
    }

    fn local_mut(&mut self) -> &mut FxHashMap<InfoOf<V>, Table<EdgeOf<V>>> {
        &mut self.local
    }

    fn t_mut(&mut self) -> &mut usize {
        &mut self.t
    }

    fn cell(&self, info: &InfoOf<V>, edge: &EdgeOf<V>) -> Option<&Encounter> {
        self.local().get(info).and_then(|table| table.get(edge))
    }

    /// An info set's own table, opened with what the view knows of it.
    fn table(&mut self, info: &InfoOf<V>) -> &mut Table<EdgeOf<V>> {
        let view = self.view();
        self.local_mut().entry(*info).or_insert_with(|| {
            info.menu()
                .map(|edge| {
                    Learned(edge, Encounter::new(view.cum_weight(info, &edge), view.cum_regret(info, &edge), 0.0, 0))
                })
                .collect()
        })
    }

    fn encounter(&mut self, info: &InfoOf<V>, edge: &EdgeOf<V>) -> &mut Encounter {
        self.table(info).entry(edge)
    }
}
