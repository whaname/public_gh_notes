# Cargo Usage

## Introduction

We can find a useful face of Rust programming from cargo's commands, we can learn a view what operations will rust reach.

## Commands

- cargo check
  - The point is that the development time cost, we cost too much on compiling, whatever, check may not find the design logic problems, but at least you can avoid basic syntax error before high time cost `cargo run`.
  - Rust's compiling is much too slow when the p
    roject is huge, check can find the compile problem before run.

- Cargo build
  - Build a useable development version.
  - package and some automatically for software publish
- cargo run
  - build and run

Shadowing 是 遮蔽的意思，意思是可以使用同一个变量名字重新赋值而不是说这个变量名就和值捆绑了，你可以给同一个变量名遮蔽上不同类型的数据 -> 方便什么来着,我忘了

## 算法

循环不变量的作用：检验算法使用的普遍性和正确性
我怎么知道我的算法是正确的呢？是可以适用于所有情况的？
想象你在数一摞牌里最大的那张。

你的做法：先拿第一张当“当前最大”，然后一张张往下看，看到更大的就换掉。

循环不变量就是一句你始终相信的话：“我手里这张，是我已经看过的所有牌里最大的。”

现在检查三件事：

    开始前：我只看了第一张，手里就是它，它当然是我看过的牌里最大的。✅

    每看一张后：新牌更大就换，不大就不换。所以看完这张后，我手里仍然是“看过的牌里最大的”。✅

    全部看完后：我已经看完了所有牌，而手里这张是“看过的所有牌里最大的”——那就是整摞牌里最大的。
