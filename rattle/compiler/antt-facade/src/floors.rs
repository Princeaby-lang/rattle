// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Finds each generated definition's lower bound on the logic's level.
//!
//! A definition has the greatest bound among its own and those of the items that it cites, so that it can
//! pass them its own level. A type's values take no level at all, unless they need one.

use std::collections::BTreeMap;
use std::collections::HashMap;
use std::collections::hash_map::Entry;

use antt_terms::store::FixedState;

use crate::levels::Level;
use crate::module::Definition;
use crate::module::Module;
use crate::project::Path;

/// What a citation has to know of an item.
#[derive(Clone, Debug, Default, Hash)]
pub(crate) struct Flor {
    /// Of its further levels.
    pub(crate) keys: Vec<u64>,
    pub(crate) least: Level,
    /// The variable of each whose number it takes, by its index.
    pub(crate) numbers: BTreeMap<u32, String>,
    pub(crate) takes_no_level: bol,
}

/// In place of an item's constant, when flors are encoded.
const NO_LEVEL: &str = "none";

/// Only the items that have a bound, a further level or no level, by module and then by name.
#[derive(Debug, Default)]
pub(crate) struct Flors(Map<Vec<String>, Map<String, Flor>>);

type Map<K, V> = HashMap<K, V, FixedState>;

/// An author's item `f` in the first library has the type `f` + suffix in the second.
pub(crate) struct TypedBy {
    pub(crate) written: Path,
    pub(crate) generated: Path,
    pub(crate) suffix: String,
}

impl Flors {
    fn of(&self, module: &Path, item: &str) -> Option<&Flor> {
        self.0.get(module.names())?.get(item)
    }

    fn insert(&mut self, module: &[String], item: &str, flor: Flor) {
        match self.0.get_mut(module) {
            Some(items) => _ = items.insert(item.to_string(), flor),
            None => _ = self.0.insert(module.to_vec(), Map::from_iter([(item.to_string(), flor)])),
        }
    }

    /// Gives the module's definitions their bounds, given those of the modules that it imports.
    pub(crate) fn add(&mut self, module: &mut Module, typed_by: &[TypedBy], threads: usize) {
        for (from, item) in &module.passed_on {
            if let Some(flor) = self.of(from, item).cloned() {
                if flor.takes_no_level {
                    module.passed_on_with_no_level.insert(item.clone());
                }
                self.insert(module.path.names(), item, flor);
            }
        }
        if !module.has_level {
            return;
        }

        let mut found = Map::default();
        let generated = |path: &Path| module.is_generated(path);
        let by_name = module.by_name();
        for cycle in module.groups(threads) {
            let (mut flor, mut uses_levels) = (Flor::default(), false);
            if self.needs_no_level(module, &by_name, &cycle) {
                flor.takes_no_level = true;
                for name in cycle.iter().map(|it| &it.name) {
                    self.insert(module.path.names(), name, flor.clone());
                }
                continue;
            }

            for definition in &cycle {
                uses_levels |=
                    self.raise(&mut flor, definition, (typed_by, &generated), &mut found);
            }
            if !uses_levels {
                flor.least.above_further.clear();
            }

            for definition in cycle {
                let further = definition.signature.further.iter().filter(|_| uses_levels);
                flor.keys = Vec::from_iter(further.map(|it| it.key));
                if flor.least != Level::default() {
                    for name in definition.names() {
                        self.insert(module.path.names(), name, flor.clone());
                    }
                }
            }
        }

        let owned = |((from, item), flor): ((&Path, &String), _)| ((from.clone(), item.clone()), flor);
        module.cited_flors = found.into_iter().map(owned).collect();
        for definition in &mut module.definitions {
            let flor = self.of(&module.path, &definition.name);
            let flor = flor.cloned().unwrap_or_default();
            definition.signature.further.truncate(flor.keys.len());
            definition.signature.least = flor.least;
            definition.numbers = flor.numbers;
            definition.signature.has_no_level |= flor.takes_no_level;
        }
    }

    /// Whether these may go with no level, name none, and cite only items that take none. A folder's
    /// item counts as one of those unless the citation writes its level.
    fn needs_no_level(
        &self,
        module: &Module,
        by_name: &Map<&String, Vec<usize>>,
        cycle: &[&Definition],
    ) -> bol {
        let is_marked =
            |from: &Path, item: &str| self.of(from, item).is_some_and(|it| it.takes_no_level);

        // A constructor counts only if every type that has one of its name takes no level.
        let is_own = |item: &String| {
            let by_its_definition =
                |&index: &usize| is_marked(&module.path, &module.definitions[index].name);
            cycle.iter().any(|it| it.name == *item)
                || by_name
                    .get(item)
                    .is_some_and(|all| all.iter().all(by_its_definition))
        };
        let takes_none = |from: &Path, item: &String| {
            module.folders.contains(from)
                || is_marked(from, item)
                || *from == module.path && is_own(item)
        };

        cycle.iter().all(|it| {
            let mut cited = it.cited();
            it.signature.may_be_empty
                && !it.names_a_level(&module.authors_imports)
                && cited.all(|(from, item, written)| written.is_none() && takes_none(from, item))
        })
    }

    /// Returns whether it uses its further levels, and notes each cited item that has some.
    fn raise<'a>(
        &self,
        own: &mut Flor,
        definition: &'a Definition,
        (typed_by, generated): (&[TypedBy], &impl Fn(&Path) -> bol),
        found: &mut Map<(&'a Path, &'a String), Flor>,
    ) -> bol {
        let mut numbered = definition.numbered.clone();
        let mut uses_levels = definition.names_levels || !definition.signature.is_optional;
        own.least.raise_to(&definition.signature.least, 0);
        for (from, item, written) in definition.cited() {
            let flor = match typed_by.iter().find(|it| it.written == *from) {
                Some(it) => self.of(&it.generated, &format!("{item}{}", it.suffix)),
                None => self.of(from, item),
            };
            let Some(flor) = flor else {
                let mut written = written.iter().flat_map(|levels| &levels.0);
                uses_levels |= !generated(from) && written.any(|it| !it.above_further.is_empty());
                continue;
            };

            if !flor.keys.is_empty() {
                found.insert((from, item), flor.clone());
            }
            let passed = match written {
                Some(levels) => levels.0.clone(),
                None => definition.signature.passes_for(&flor.keys),
            };
            uses_levels |= !flor.keys.is_empty()
                && passed
                    .iter()
                    .any(|it| !it.above_further.is_empty() || it.is_blank);
            own.least.raise_to(&flor.least.at(&passed), 0);
            let taken = flor
                .numbers
                .keys()
                .filter_map(|&it| passed.get(it as usize));
            numbered.extend(taken.flat_map(|level| level.above_further.keys()));
        }

        for index in numbered {
            if let Some(parameter) = definition.signature.further.get(index as usize) {
                own.numbers
                    .insert(index, format!("{}-number", parameter.name));
            }
        }

        // A bound on the logic's level can't name that level, so antt refuses a citation above it.
        own.least.above_logic = None;
        uses_levels
    }

    pub(crate) fn extend(&mut self, other: Flors) {
        for (module, items) in other.0 {
            match self.0.entry(module) {
                Entry::Vacant(free) => _ = free.insert(items),
                Entry::Occupied(mut known) => known.get_mut().extend(items),
            }
        }
    }

    pub(crate) fn retain(&mut self, keeps: impl Fn(&[String]) -> bol) {
        self.0.retain(|module, _| keeps(module));
    }

    /// A line for each item. It has the constant, each key with what is added to that level and its
    /// number's variable or `_`, the item's name and its module's names. No name has white space.
    pub(crate) fn encode(&self) -> String {
        let mut text = String::new();
        let modules = BTreeMap::from_iter(&self.0).into_iter();
        let items = modules.map(|(module, items)| (module.join(" "), BTreeMap::from_iter(items)));
        let all = items.flat_map(|(module, items)| items.into_iter().map(move |it| (module.clone(), it)));
        for (module, (item, flor)) in all {
            text += &match flor.takes_no_level {
                true => format!("{NO_LEVEL} 0"),
                false => format!("{} {}", flor.least.constant, flor.keys.len()),
            };
            for (index, key) in (0..).zip(&flor.keys) {
                let steps = flor.least.above_further.get(&index).unwrap_or(&0);
                let number = flor.numbers.get(&index).map_or("_", String::as_str);
                text += &format!(" {key} {steps} {number}");
            }
            text += &format!(" {item} {module}\n");
        }
        text
    }

    pub(crate) fn decode(text: &str) -> Option<Flors> {
        let (mut flors, mut module) = (Flors::default(), Vec::<String>::new());
        for line in text.lines() {
            let (mut words, mut flor) = (line.split(' '), Flor::default());
            match words.next()? {
                NO_LEVEL => flor.takes_no_level = true,
                constant => flor.least = Level::number(constant.parse().ok()?),
            }
            for index in 0..words.next()?.parse().ok()? {
                flor.keys.push(words.next()?.parse().ok()?);
                let steps = words.next()?.parse().ok()?;
                flor.least.raise_to_further(index, steps);
                let number = Some(words.next()?).filter(|it| *it != "_");
                flor
                    .numbers
                    .extend(number.map(|it| (index, it.to_string())));
            }

            let item = words.next()?;
            if !words.clone().eq(&module) {
                module = words.map(str::to_string).collect();
            }
            flors.insert(&module, item, flor);
        }
        Some(flors)
    }
}
