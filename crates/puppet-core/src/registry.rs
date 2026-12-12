//! Resolve single inheritance before processing any source blocks.
use std::collections::{HashMap, HashSet};

use crate::{classes::ConcreteClass, parameter::Parameter};

#[derive(Clone, Copy)]
pub(crate) enum ClassKind {
    Abstract,
    Concrete(ConcreteClass),
}

pub(crate) struct Class {
    pub name: &'static str,
    pub parent: Option<&'static str>,
    pub kind: ClassKind,
    pub parameters: &'static [Parameter],
    pub children: &'static [&'static str],
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum RegistryError {
    DuplicateClass(&'static str),
    UnknownParent(&'static str, &'static str),
    UnknownChild(&'static str, &'static str),
    InheritanceCycle(&'static str),
    DuplicateParameter(&'static str, &'static str),
    InvalidDefault(&'static str, &'static str),
}

#[derive(Clone)]
pub(crate) struct ResolvedClass {
    pub name: &'static str,
    kind: ClassKind,
    lineage: HashSet<&'static str>,
    pub parameters: Vec<Parameter>,
    children: Vec<&'static str>,
}

impl ResolvedClass {
    pub fn is_a(&self, name: &str) -> bool {
        self.lineage.contains(name)
    }

    pub fn parameter(&self, name: &str) -> Option<&Parameter> {
        self.parameters.iter().find(|p| p.name == name)
    }

    pub fn allows_child(&self, child: &Self) -> bool {
        self.children.iter().any(|name| child.is_a(name))
    }
}

pub(crate) struct ClassRegistry {
    classes: HashMap<&'static str, ResolvedClass>,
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
            for &child in class.children {
                if !pending.contains_key(child) {
                    return Err(RegistryError::UnknownChild(class.name, child));
                }
            }
        }

        let mut registry = Self {
            classes: HashMap::new(),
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
        if self.classes.contains_key(name) {
            return Ok(());
        }
        // All references exist. A class in neither map is on the active parent chain.
        let class = pending
            .remove(name)
            .ok_or(RegistryError::InheritanceCycle(name))?;
        let mut resolved = if let Some(parent) = class.parent {
            self.resolve(parent, pending)?;
            ResolvedClass {
                name,
                kind: class.kind,
                ..self.classes[parent].clone()
            }
        } else {
            ResolvedClass {
                name,
                kind: class.kind,
                lineage: HashSet::new(),
                parameters: Vec::new(),
                children: Vec::new(),
            }
        };
        resolved.lineage.insert(name);
        resolved.children.extend_from_slice(class.children);
        for &parameter in class.parameters {
            if resolved.parameter(parameter.name).is_some() {
                return Err(RegistryError::DuplicateParameter(name, parameter.name));
            }
            if !parameter.has_valid_default() {
                return Err(RegistryError::InvalidDefault(name, parameter.name));
            }
            resolved.parameters.push(parameter);
        }
        self.classes.insert(name, resolved);
        Ok(())
    }

    pub fn get(&self, name: &str) -> Option<&ResolvedClass> {
        self.classes.get(name)
    }

    pub fn concrete(&self, name: &str) -> Option<(&ResolvedClass, ConcreteClass)> {
        let class = self.get(name)?;
        match class.kind {
            ClassKind::Abstract => None,
            ClassKind::Concrete(kind) => Some((class, kind)),
        }
    }
}

#[cfg(test)]
mod tests;
