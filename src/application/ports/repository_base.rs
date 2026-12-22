pub trait ErrorType {
    type Error;
}

pub trait ReadOperations<Entity>: ErrorType {
    fn one(&self, pred: &dyn Fn(&Entity) -> bool) -> Result<Option<Entity>, Self::Error>;
    fn filter(&self, pred: &dyn Fn(&Entity) -> bool) -> Result<Vec<Entity>, Self::Error>;
    fn all(&self) -> Result<Vec<Entity>, Self::Error>;
    fn exists(&self, pred: &dyn Fn(&Entity) -> bool) -> Result<bool, Self::Error>;
    fn count(&self, pred: &dyn Fn(&Entity) -> bool) -> Result<usize, Self::Error>;
}

pub trait WriteOperations<Entity>: ErrorType {
    fn save(&mut self, entity: &Entity) -> Result<(), Self::Error>;
    fn update(&mut self, entity: &Entity) -> Result<(), Self::Error>;
    fn delete(&mut self, entity: &Entity) -> Result<(), Self::Error>;
    fn delete_one(&mut self, pred: &dyn Fn(&Entity) -> bool) -> Result<(), Self::Error>;
    fn clear(&mut self) -> Result<(), Self::Error>;
}

pub trait RepositoryBase<Entity>: ReadOperations<Entity> + WriteOperations<Entity> {}

// impl<E, T> RepositoryBase<E> for T where T: ReadOperations<E> + WriteOperations<E> {}
