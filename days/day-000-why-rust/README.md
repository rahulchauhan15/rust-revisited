# Day 0: Why Rust?

If you follow programming discussions, you have probably seen people talking about moving a service from another language to Rust. Sometimes there is a good reason for it. But a rewrite is not automatically an improvement.

Before we get into Rust syntax, I want to look at the problem Rust was built to address, how it approaches that problem, and why teams sometimes choose it.

## Start with a memory bug

Think of a program that stores a user's name in memory. Another part of the program keeps a reference to that name, so it can read the same data without making a separate copy.

Now imagine the name's memory is released, but the second part still tries to use the old reference.

That is a **use-after-free** bug. The reference is no longer valid. The memory might have been reused for something else, so reading it is unsafe.

Another example is writing past the end of an allocated area of memory. A program expects ten positions, but tries to write to an eleventh. If that write is allowed, it can corrupt unrelated data.

These are **memory-safety problems**. They are not the same as normal mistakes in business logic. A wrong tax calculation might produce a bad result; an invalid memory access can corrupt data or cause a crash.

Rust is designed to prevent these invalid memory accesses in **safe Rust code**. It checks rules about how values are owned and borrowed. For example, a safe reference cannot outlive the value it points to. We will learn those rules with code later; for now, the important part is the problem they protect us from. [Rust Book: References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)

## How is Rust different?

Programs need a way to release memory that is no longer needed. There is more than one way to do this.

Languages such as Go use **garbage collection**: a part of the runtime finds memory that is no longer reachable and reclaims it. C and C++ also let developers manage resources directly; C++ has tools such as RAII and smart pointers to help with automatic cleanup. These are different approaches with different trade-offs.

Rust takes another approach called **ownership**:

- A value has an owner.
- Code can borrow a value without becoming its owner.
- The compiler checks the rules about those uses.
- When an owner goes out of scope, its value is normally dropped, and resources it owns can be released.

That last step happens **when the program runs**, not while it compiles. The compiler checks the ownership rules ahead of time; the compiled program performs the cleanup. Rust programs can still allocate memory for things like growing strings and lists. [Rust Book: What Is Ownership?](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)

This is why Rust can provide strong memory-safety guarantees in safe code without requiring a garbage collector to manage ordinary ownership. It also explains part of the learning curve: you have to understand which part of your program owns data and which parts only borrow it.

## Where did Rust come from?

Rust began with Graydon Hoare's work and grew with Mozilla's support. Mozilla describes an early public presentation in **2010**. Rust reached its first stable release, **Rust 1.0, on May 15, 2015**. Its aim was to combine low-level control with safety and efficiency. [Mozilla's history](https://blog.mozilla.org/en/mozilla/mozilla-welcomes-the-rust-foundation/) | [Rust 1.0 announcement](https://blog.rust-lang.org/2015/05/15/Rust-1.0/)

## Why are teams adopting Rust?

There is not one reason that applies to every project. Two real examples show why the details matter.

### Android: reducing security risks

Google has been introducing Rust into Android as an alternative to C and C++ for systems code. In a [November 2025 engineering report](https://blog.google/security/rust-in-android-move-fast-fix-things/), the Android team explained that memory safety was a major reason for the decision. Its strategy puts particular emphasis on preventing new vulnerabilities in new code.

That does **not** mean Android rewrote everything in Rust. The useful lesson is that Rust can reduce a category of memory-safety risk where low-level code still matters.

### Discord: fixing a specific performance problem

In [February 2020, Discord described rewriting its Read States service from Go to Rust](https://discord.com/blog/why-discord-is-switching-from-go-to-rust). The Go version had occasional response-time spikes. After investigating, the team linked those spikes to garbage-collection work scanning a large cache. The Rust version avoided that particular source of pauses.

Go already manages memory safely. This was a decision about the behaviour of **one service**, not proof that every Go application should be rewritten in Rust.

Both cases started with a problem. That is more useful than simply saying that a team 'moved to Rust'.

## What Rust will not fix for you

Rust cannot tell whether your application charges the correct price, sends the correct response, or makes a sensible database query. Memory safety and application correctness are not the same thing.

Imagine a request takes 900 milliseconds: 800 milliseconds waiting for a database query and 100 milliseconds doing application work. If the database query stays the same, changing only the application language does not remove those 800 milliseconds. You need to find where the time is going before deciding what to change.

Rust also does not promise that code is free of every bug or memory leak. Unsafe Rust exists for low-level operations whose safety the compiler cannot fully check, and incorrect unsafe code can break memory safety. [Rust Book: Unsafe Rust](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html) | [Rustonomicon: Leaking](https://doc.rust-lang.org/nomicon/leaking.html)

## So when should you consider Rust?

Rust is worth looking at when memory safety, control over resources, or predictable performance matter enough to justify its learning and development costs. That can include systems software and parts of backend services.

It is not a rule that every new API or existing service needs Rust. First understand the workload, the actual problem, and the people who will maintain the code. Then decide whether Rust solves something important for that project.

That is the starting point for this series: **understand the problem first, then learn the language and the decisions behind the code.**

Next is **Day 1**, where we will use Cargo, run a small Rust program, and start reading what the compiler tells us. Exercises and runnable examples begin there.

[Learning home](../../README.md) | [Setup guide](../../START_HERE.md) | [Discussions](https://github.com/rahulchauhan15/rust-revisited/discussions)
