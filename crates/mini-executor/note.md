# Chapter 1
## Chapter1.1 为什么使用异步
定义（规范）：异步编程，或者叫做异步，是一种并发编程模型。能够在一小撮OS线程上运行一大堆并发任务，同时还能通过 `async/await` 语法，保持原本同步变成的观感.
### 异步 vs 其他并发模型
常规的并发模型
1. OS线程：不需要编程模型做任何改动，这使得表达并发很容易。线程之间的同步困难，性能开销大。
2. 事件驱动编程：高性能，但是可能导致冗长，“非线性”的控制流。数据流和错误传播难以跟进。
3. 协程：就像线程，但不需要改变编程模。像异步，支持大量的任务。抽象了对于系统编程和自定义运行时实现非常重要的底层细节。
4. actor模型：把所有的并发计算分割为成为actor的单元，相符之间通过易错的信息传递进行沟通，类似于分布式系统。
### Rust的异步 vs 其他语言的
1. Rust中Futures是惰性的，并且只有被轮询到才会进一步执行。丢弃(Dropping)一个future可以阻止他进行执行。
2. Rust中异步是零成本的。也就是使用异步时可以不需要对分配或动态分发。
3. Rust不提供内置运行时。
4. Rust里单线程的和多线程的运行时都可用，且会有不同的优劣。
### Rust中的异步 vs 线程
Rust中异步的首选替代时使用OS线程，可以直接通过 `std::thread` 或者间接通过线程池来使用。
1. OS线程：适合少量任务，因为线程会有CPU和内存开销。
2. 异步：极大地降低了CPU和内存开销，尤其时在负载大量越过IO边界的任务，例如数据库和服务器。并且异步运行时使用少量（昂贵的）线程来处理大量（便宜的）任务，可以处理比
OS线程更高数量级的任务。
### 例子：并发下载
````
fn get_two_sites() {
    let thread_one = thread::spawn(|| download("https:://www.foo.com"));
    let thread_two = thread::spawn(|| download("https:://www.bar.com"));
    
    // 等待两个线程下载完毕
    thread_one.join().expect("thread one panicked");
    thread_two.join().expect("thread two panicked");
}
````
下载网页这个小任务创建线程很浪费。容易变成功能瓶颈。
异步Rust的写法为
````
async fn get_two_sites_async() {
    // 创建两个不同的 "futures" 创建完成之后将异步下载网页。
    let future_one = download_async("https:://www.foo.com");
    let future_two = download_async("https:://www.bar.com");
    
    // 同时运行两个 "futures" 直到完成。
    join!(future_one, future_two);
}
````


## Chapter 1.2 异步Rust编程的目前状态
异步Rust的特点：
1. 为典型的并发负载提供优秀的运行时性能。
2. 更频繁地与先进的语言特性交互，比如 lifetime 和 pinning
3. 一些兼容性保证，例如同步和异步代码之间，以及不同异步运行时之间的兼容性。
4. 更高的维护负担。
### 语言和库支持
同时依赖语言特性和库支持：
1. 最基础的traits，类型(types)和函数（functions），例如 `Future` trait由标准库提供。
2. `async/await` 语法由编译器直接支持。
3. 很多工具类型、宏和函数由 `futures`库提供。
4. 异步代码的执行、IO和任务生成均有 “异步进行时”提供支持，如果Tokio。
### 编译与调试
多是情况下，编译器和运行时的错误异步Rust和同步工作方式相同。
#### 编译错误
异步Rust依赖于更复杂的语言特性，可能更频繁遇到。
#### 运行时错误
异步函数都会在底层生成一个状态机。异步Rust中的堆栈追踪通常会包含这些状态机的细节，以及来自运行时的函数调用。
#### 新失败模式
新的失败模式可以在异步Rust中使用。
### 兼容性考虑
异步的和同步的代码不总是能自由地结合在一起。甚至异步代码之间也不总是能够自由地组合在一起。

## Chapter 1.2 async/.await初步
`async/.await`是Rust内置语法，让异步函数编写的像同步代码。
`async`将代码块转换成实现了`Future` trait的状态机。使用同步方法调用阻塞函数会阻塞整个线程。
但是阻塞`Future` 只会让出线程控制权，让其他 `Future`继续执行。