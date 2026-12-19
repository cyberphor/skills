---
name: mui-components
description: Creates, reviews, and updates Material UI (MUI) components. Use when asked to create, review, or update an MUI component.
metadata:
  author: Victor Fernandez III
---

## Prerequisites

For local verification, check if the tools listed below are installed. If any of them are not installed, stop what you are doing, report which tools are missing, and do not continue.

* The project’s package manager
* A web browser

## Creating MUI Components

1. Check the installed `@mui/material` version and the project’s theme.
2. Choose a component that matches the interaction, such as a [Button](https://mui.com/material-ui/react-button/) for an action.
3. Give each control an accessible name.
4. Identify which component owns the state and which receives it, as in the [save button example](references/example-save-button.md).
5. Use theme colors and spacing for styles specific to the component.

## Reviewing MUI Components

1. Check that users can reach and operate each control with the keyboard.
2. Verify that focus stays visible in each supported theme.
3. Check each [TextField](https://mui.com/material-ui/react-text-field/) for a visible label and actionable error text, as in the [project name review](references/example-project-name.md).
4. Test long labels and narrow viewports for clipping or overlap.

## Updating MUI Components

1. Check which callers depend on the current props, callbacks, and default values.
2. Choose the [customization method](https://mui.com/material-ui/customization/how-to-customize/) that matches the scope of the change.
3. Use `sx` for one instance and theme overrides for shared defaults.
4. Run the project’s type checks and component tests.
5. Verify the changed interaction in the browser at each affected breakpoint, as in the [responsive action bar](references/example-action-bar.md).
