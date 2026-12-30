use iced::Task;
use iced::futures::channel::mpsc;

#[cfg(not(test))]
pub(super) fn blocking<T: Send + 'static>(
    work: impl FnOnce(mpsc::Sender<T>) + Send + 'static,
) -> Task<T> {
    iced_runtime::task::blocking(work)
}

#[cfg(test)]
pub(super) fn blocking<T: Send + 'static>(
    work: impl FnOnce(mpsc::Sender<T>) + Send + 'static,
) -> Task<T> {
    let (sender, receiver) = mpsc::channel(1);
    work(sender);
    Task::stream(receiver)
}
