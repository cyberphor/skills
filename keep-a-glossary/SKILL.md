---
name: keep-a-glossary
description: Keeps a glossary to capture domain-specific language. Use when discussing what something means. 
compatibility: The add-term script requires Python 3.9 or later and POSIX file locking.
metadata:
  author: Victor Fernandez III
---

## How to Keep a Glossary

* If there isn't a glossary (i.e., `GLOSSARY.md`), offer to create one. 
* When creating or editing a glossary, use [the provided template](assets/TEMPLATE.md) and make sure terms stay in alphabetical order. 
* If the glossary doesn't contain a entry for the topic being discussed, offer to add one. 
* If what the user is saying conflicts with how a given topic is defined in the glossary, point out the difference and ask which meaning applies.
* Use edge cases to clarify where related concepts interact and how they differ.
* Do not put anything other than definitions in the glossary. 

## Add a Term

Run the [add_term.py](scripts/add_term.py) script from the directory containing `GLOSSARY.md`. Pass the term and its definition as two arguments. The script inserts the term alphabetically and reports an error if that term already exists.

```bash
python3 /path/to/keep-a-glossary/scripts/add_term.py "Book copy" "An individual physical copy of a book."
```
