# Getting started with Rust

Your first goal is to run a small Rust program, change its message, and run it again.

You do not need to know Rust yet. The later lessons assume you have seen basic programming ideas, such as variables and functions, in another language. If programming itself is new to you, ask about unfamiliar terms and take the extra time you need.

## 1. Install Rust

Follow the [official installation guide](https://rust-lang.org/tools/install/) for your operating system, including any additional build tools it asks you to install.

After installation, open a terminal. You can use PowerShell on Windows or Terminal on macOS or Linux. Enter these commands one at a time:

```bash
rustc --version
cargo --version
```

Both commands should print version information. `rustc` is the Rust compiler. Cargo is the tool we will use to create, build, and run Rust projects.

If either command is not recognised, reopen the terminal and check the [installation troubleshooting guide](https://doc.rust-lang.org/book/ch01-01-installation.html#troubleshooting).

## 2. Run your first program

Choose a folder for your practice projects and open a terminal there. This setup exercise can be outside the lesson repository.

Run:

```bash
cargo new rust_first_run --vcs none
cd rust_first_run
cargo run
```

The first command creates a project. The second moves your terminal into its folder. The third builds and runs the program.

Along with Cargo's build messages, you should see:

```text
Hello, world!
```

That output came from the separate `rust_first_run` practice project. Day 1 is in this repository and must be run from its root folder instead.

The program is in `src/main.rs`. Its project settings are in `Cargo.toml`. You can read more in the [official introduction to Cargo](https://doc.rust-lang.org/book/ch01-03-hello-cargo.html).

## 3. Change the message

Open `src/main.rs` in your text editor. Replace the text `Hello, world!` with a short message of your own. Keep the quotation marks and the rest of the code in place, then save the file.

From the same terminal, run:

```bash
cargo run
```

Your new message should appear. If the old message appears, check that you saved the file and are running the project you edited.

Can you name the file you changed and the command you used? That is enough for this first step. We'll explain the Rust syntax as the lessons progress.

## 4. Get the lesson code

You can read the lessons on GitHub. Use **Code -> Download ZIP** on the repository's main page and extract the files, or clone the repository if you already use Git. GitHub's [download guide](https://docs.github.com/en/repositories/working-with-files/using-files/downloading-source-code-archives) shows the ZIP option.

After downloading or cloning the lesson code, open a terminal in the repository root: the folder containing `README.md` and the root `Cargo.toml`. Do not stay in `rust_first_run`. Run the beginner Day 1 example there:

```bash
cargo run
```

It prints:

```text
The hall has 48 seats.
Chair balance (positive = free; negative = chairs short): 5
Tables: 8; chairs per table: 6.
Full groups of 6: 7; guests left over: 1.
7 / 2 = 3; 7.0 / 2.0 = 3.5.
2 + 3 * 4 = 14; (2 + 3) * 4 = 20.
Rental cost per table: 12.5; hall open: true.
```

The other Day 1 tracks and their commands are on the [lesson page](days/day-001-named-values-and-arithmetic/README.md).

Keep your exercise attempts in a place you can find again. A downloaded ZIP is a snapshot, so you will need a fresh download to get later lessons.

For supported short snippets, you can also try the [Rust Playground](https://play.rust-lang.org/) in your browser while you set up your computer.

## 5. Ask for help

Open a question in **Q&A** in [Discussions](https://github.com/rahulchauhan15/rust-revisited/discussions). Posting there requires a GitHub account.

Tell me the step you reached, your operating system, the command you ran, and the folder you ran it from. Include what you expected and the output or error you saw.

Copying the error text is useful even when you do not understand it yet.

## What comes next?

Read [Day 0: Why Rust?](days/day-000-why-rust/README.md) if you haven't already, then follow the [Day 1 lesson](days/day-001-named-values-and-arithmetic/README.md). The [lesson index](README.md#lessons) lists what is published.
