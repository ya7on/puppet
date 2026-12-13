//! Resolve single inheritance before processing any source blocks.
use std::collections::{HashMap, HashSet};

use crate::{constraints, ids::ClassId, parameter::Parameter, types::Type};

pub(crate) struct Class {
    pub is_abstract: bool,
    pub name: &'static str,
    pub parent: Option<&'static str>,
    pub parameters: &'static [Parameter],
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum RegistryError {
    DuplicateClass(&'static str),
    UnknownParent(&'static str, &'static str),
    UnknownReference(&'static str, &'static str),
    InheritanceCycle(&'static str),
    DuplicateParameter(&'static str, &'static str),
    InvalidConstraints(&'static str, &'static str),
    InvalidDefault(&'static str, &'static str),
}

#[derive(Clone)]
pub(crate) struct ResolvedClass {
    pub id: ClassId,
    pub is_abstract: bool,
    pub name: &'static str,
    lineage: HashSet<&'static str>,
    pub parameters: Vec<Parameter>,
}

impl ResolvedClass {
    pub fn is_a(&self, name: &str) -> bool {
        self.lineage.contains(name)
    }

    pub fn slot(&self, name: &str) -> Option<usize> {
        self.parameters.iter().position(|p| p.name == name)
    }
}

pub(crate) struct ClassRegistry {
    names: HashMap<&'static str, ClassId>,
    classes: Vec<ResolvedClass>,
}

impl ClassRegistry {
    pub fn new(definitions: &[Class]) -> Result<Self, RegistryError> {
        let mut pending = HashMap::new();
        for class in definitions {
            if pending.insert(class.name, class).is_some() {
                return Err(RegistryError::DuplicateClass(class.name));
            }
        }
        for class in definitions {
            if let Some(parent) = class.parent
                && !pending.contains_key(parent)
            {
                return Err(RegistryError::UnknownParent(class.name, parent));
            }
            for parameter in class.parameters {
                let mut kind = parameter.kind;
                while let Type::Array(element) = kind {
                    kind = *element;
                }
                if let Type::Ref(target) = kind
                    && !pending.contains_key(target)
                {
                    return Err(RegistryError::UnknownReference(class.name, target));
                }
            }
        }

        let mut registry = Self {
            names: HashMap::with_capacity(definitions.len()),
            classes: Vec::with_capacity(definitions.len()),
        };
        for class in definitions {
            registry.resolve(class.name, &mut pending)?;
        }
        Ok(registry)
    }

    fn resolve(
        &mut self,
        name: &'static str,
        pending: &mut HashMap<&'static str, &Class>,
    ) -> Result<(), RegistryError> {
        if self.names.contains_key(name) {
            return Ok(());
        }
        // All references exist. A class in neither map is on the active parent chain.
        let class = pending
            .remove(name)
            .ok_or(RegistryError::InheritanceCycle(name))?;
        let mut resolved = if let Some(parent) = class.parent {
            self.resolve(parent, pending)?;
            ResolvedClass {
                id: ClassId(self.classes.len()),
                is_abstract: class.is_abstract,
                name,
                ..self.classes[self.names[parent].0].clone()
            }
        } else {
            ResolvedClass {
                id: ClassId(self.classes.len()),
                is_abstract: class.is_abstract,
                name,
                lineage: HashSet::new(),
                parameters: Vec::new(),
            }
        };
        resolved.lineage.insert(name);
        for &parameter in class.parameters {
            if resolved.slot(parameter.name).is_some() {
                return Err(RegistryError::DuplicateParameter(name, parameter.name));
            }
            if !parameter.constraints.is_empty()
                && constraints::maximum(parameter.kind, parameter.constraints).is_none()
            {
                return Err(RegistryError::InvalidConstraints(name, parameter.name));
            }
            if !parameter.has_valid_default() {
                return Err(RegistryError::InvalidDefault(name, parameter.name));
            }
            resolved.parameters.push(parameter);
        }
        self.names.insert(name, resolved.id);
        self.classes.push(resolved);
        Ok(())
    }

    pub fn classes(&self) -> &[ResolvedClass] {
        &self.classes
    }

    pub fn get(&self, name: &str) -> Option<&ResolvedClass> {
        Some(&self.classes[self.names.get(name)?.0])
    }
}

#[cfg(test)]
mod tests;
