use std::sync::atomic::compiler_fence;
use futures::executor::block_on;
fn main() {
    let future = hello_world(); //
    block_on(future);
    // block_on将当前线程阻塞，直到提供的future执行完毕。
    let song = block_on(learn_song());
    block_on(sing_song(song));
    block_on(dance());

    block_on(async_main());
}

// async关键字让整个代码块转换为实现了Future trait的状态机。
// async fn函数返回实现了Future的类型，执行这个Future需要执行器executor
async fn do_something() {

}

async fn hello_world() {
    println!("hello, world!");
}

// async fn函数中可以使用.await来等待其他实现了Future trait的类型的完成。
// 例如另外一个async fn的输出，但是和block_on不同，.await不会阻塞当前的线程，而是异步的等待future的完成
// 当前future无法进行下去时，允许其他任务运行。
struct Song;
async fn learn_song() -> Song {
    Song
}
async fn sing_song(song: Song) {}
async fn dance() {}

async fn learn_and_sing() {
    // 在sing_song之前等待learn_song的完成
    // 使用.await可以防止直接阻塞当前整个线程，只是阻塞当前的future
    let song = learn_song().await;
    sing_song(song).await;
}

async fn async_main() {
    let f1 = learn_and_sing();
    let f2 =dance();
    // join!可以等待多个futures
    // 如果当前阻塞learn_and_sing,我们可以执行dance
    // 如果阻塞dance, 可以执行learn_and_sing
    // 
    futures::join!(f1, f2);
}