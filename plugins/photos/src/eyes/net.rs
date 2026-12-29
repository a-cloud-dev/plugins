use rten::{Model, NodeId, Value, ValueOrView};
use rten_tensor::NdTensor;
use rten_tensor::prelude::*;

pub struct Net {
    model: Model,
    cuts: &'static [&'static str],
}

pub struct Run<'a> {
    net: &'a Net,
    held: Vec<(NodeId, Value)>,
    next: usize,
}

impl Net {
    pub fn new(content: Vec<u8>, cuts: &'static [&'static str]) -> Option<Self> {
        let model = Model::load(content).ok()?;
        Some(Self { model, cuts })
    }

    pub fn begin(&self, shape: [usize; 4], numbers: Vec<f32>) -> Option<Run<'_>> {
        let input = *self.model.input_ids().first()?;
        let numbers = NdTensor::try_from_data(shape, numbers).ok()?;
        Some(Run {
            net: self,
            held: vec![(input, Value::from(numbers))],
            next: 0,
        })
    }
}

impl Run<'_> {
    pub fn goes_on(&mut self) -> Option<bool> {
        let Net { model, cuts } = self.net;
        let ids = match cuts.get(self.next) {
            Some(cut) => vec![model.find_node(cut)?],
            None => model.output_ids().to_vec(),
        };
        let held = std::mem::take(&mut self.held).into_iter();
        let inputs = held.map(|(id, value)| (id, ValueOrView::from(value)));
        let found = model.run(inputs.collect(), &ids, None).ok()?;
        self.held = ids.into_iter().zip(found).collect();
        self.next += 1;
        Some(self.next <= cuts.len())
    }

    pub fn answer(&self, name: &str) -> Option<Vec<f32>> {
        let id = self.net.model.find_node(name)?;
        let (_, value) = self.held.iter().find(|(held, _)| *held == id)?;
        match value {
            Value::FloatTensor(numbers) => Some(numbers.to_vec()),
            _ => None,
        }
    }
}
