use source::map::Region;

pub enum Edit {
    Insert(Insertion),
    Delete(Deletion),
    Substitute(Substitution),
}

pub struct Insertion {}

pub struct Deletion {
    region: Region,
}

pub struct Substitution {}
