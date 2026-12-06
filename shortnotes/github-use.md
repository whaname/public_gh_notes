直接在终端完成 GitHub 日常操作：登录、克隆仓库、创建仓库、提交 Pull Request、管理 Issue、查看 Actions 等。

注意：`gh` 和 `git` 是两个不同的工具：

- `git`：管理本地版本历史、分支、提交。
- `gh`：通过 GitHub API 管理 GitHub 上的仓库、Issue、PR 等。
- 两者配合使用效果最好。

## **1. 安装 GitHub CLI**

先检查 Debian 仓库是否提供：

```
sudo apt update
apt policy gh
```

如果有候选版本，直接安装：

```
sudo apt install gh git
```

检查版本：

```
gh --version
git --version
```

如果 Debian 仓库版本较旧，我更建议使用 GitHub 官方 APT 源。GitHub 官方目前也推荐这种方式。

[image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

GitHub+1



```
sudo apt install wget ca-certificates

sudo mkdir -p -m 755 /etc/apt/keyrings

sudo wget -qO /etc/apt/keyrings/githubcli-archive-keyring.gpg \
  https://cli.github.com/packages/githubcli-archive-keyring.gpg

sudo chmod go+r /etc/apt/keyrings/githubcli-archive-keyring.gpg

echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/githubcli-archive-keyring.gpg] https://cli.github.com/packages stable main" \
  | sudo tee /etc/apt/sources.list.d/github-cli.list

sudo apt update
sudo apt install gh
```

## **2. 登录 GitHub**

运行：

```
gh auth login
```

按照提示选择：

```
? What account do you want to log into?
> GitHub.com

? What is your preferred protocol for Git operations?
> HTTPS

? Authenticate Git with your GitHub credentials?
> Yes

? How would you like to authenticate GitHub CLI?
> Login with a web browser
```

随后：

1. 终端会显示一次性验证码。
2. 打开提示的网址。
3. 输入验证码。
4. 在浏览器中授权。

验证登录：

```
gh auth status
```

查看当前账户：

```
gh api user --jq .login
```

## **3. 最常用的命令**

### **A. 搜索和克隆仓库**

搜索项目：

```
gh search repos "rust terminal editor"
```

克隆项目：

```
gh repo clone cli/cli
```

查看仓库：

```
gh repo view cli/cli
```

在浏览器打开仓库：

```
gh repo view cli/cli --web
```

### **B. 创建自己的 GitHub 仓库**

进入项目目录：

```
mkdir my-project
cd my-project

git init
```

创建 README：

```
echo "# My Project" > README.md
```

提交：

```
git add .
// what does this exactly done?
git commit -m "Initial commit"
```

创建 GitHub 远程仓库并推送：

```
gh repo create my-project --public --source=. --remote=origin --push
```

如果希望仓库私有，把 `--public` 换成 `--private`。

### **C. 管理 Pull Request**

查看 PR：

```
gh pr list
```

查看某个 PR：

```
gh pr view 12
```

创建 PR：

```
gh pr create
```

合并 PR：

```
gh pr merge 12
```

### **D. 管理 Issue**

查看 Issue：

```
gh issue list
```

创建 Issue：

```
gh issue create
```

查看 Issue：

```
gh issue view 12
```

### **E. 查看 GitHub Actions**

查看工作流：

```
gh workflow list
```

查看最近运行：

```
gh run list
```

查看某次运行日志：

```
gh run view
```

## **4. 我建议你掌握的日常工作流**

如果你以后主要在 Debian 上做 Rust、Python、AI 项目开发，可以记住这组命令：

| 任务         | 命令                         |
| ---------- | -------------------------- |
| 搜索开源项目     | `gh search repos "关键词"`    |
| 克隆项目       | `gh repo clone OWNER/REPO` |
| 查看项目       | `gh repo view`             |
| 创建仓库       | `gh repo create`           |
| Fork 项目    | `gh repo fork OWNER/REPO`  |
| 查看 PR      | `gh pr list`               |
| 查看 Issue   | `gh issue list`            |
| 查看 Actions | `gh run list`              |
| 查看 Release | `gh release list`          |
| 浏览器打开仓库    | `gh repo view --web`       |

## **5. 一个很实用的技巧：命令补全**

如果你使用 Bash：

```
gh completion -s bash \
  | sudo tee /etc/bash_completion.d/gh > /dev/null
```

如果使用 Zsh：

```
gh completion -s zsh
```

还可以查看所有命令：

```
gh help
```

查看具体命令的帮助：

```
gh help repo
gh help pr
gh help issue
```

## **6. 官方资料**

- [GitHub CLI 官方网站](https://cli.github.com/?utm_source=chatgpt.com)
- [Linux / Debian 安装文档](https://github.com/cli/cli/blob/trunk/docs/install_linux.md?utm_source=chatgpt.com)
- [GitHub CLI 完整命令手册](https://cli.github.com/manual/?utm_source=chatgpt.com)

**我的建议：** 不要把 GitHub CLI 当成 Git 的替代品，而是把它当成 GitHub 的终端管理接口。熟悉 `git + gh` 后，你基本可以不打开 GitHub 网页完成大部分日常开发协作。

