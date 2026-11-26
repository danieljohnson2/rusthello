/// An extension to provide take_up_to()
pub trait IterExt: Iterator + Sized {
    /// This yields each item of the input until one passes the predicate;
    /// it then returns that item, and stops afterwards.
    fn take_up_to<P>(self, pred: P) -> TakeUpTo<Self, P>
    where
        P: FnMut(&Self::Item) -> bool,
    {
        TakeUpTo {
            iterator: self,
            pred,
            done: false,
        }
    }
}

impl<I: Iterator> IterExt for I {}

/// Holds the state needed for take_up_to.
pub struct TakeUpTo<I, P> {
    iterator: I,
    pred: P,
    done: bool,
}

impl<I, P> Iterator for TakeUpTo<I, P>
where
    I: Iterator,
    P: FnMut(&I::Item) -> bool,
{
    type Item = I::Item;
    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }

        let item = self.iterator.next()?;
        self.done = (self.pred)(&item);
        Some(item)
    }
}
