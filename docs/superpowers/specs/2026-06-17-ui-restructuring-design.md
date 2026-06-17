# AlgoHelper UI Restructuring Design

## Overview
Restructure algohelper to match algocode's UI architecture with a menu bar on the titlebar and a left sidebar.

## Current State
- Simple workspace with TitleBar showing "AlgoHelper"
- Tab bar for student devices
- Student tab with code editor
- Add dialog for adding students
- No menu bar on titlebar
- No sidebar

## Target State
- Menu bar on titlebar with File, Students, Help menus
- Left sidebar (Activity Bar) with student list and settings
- Consistent UI/UX with algocode

## Architecture

### 1. Menu Bar (Titlebar)
- **File Menu**: Add Student, Remove Student, Quit
- **Students Menu**: Refresh All, Clear All, Show Device IDs
- **Help Menu**: About, Quick Start Guide

### 2. Left Sidebar (Activity Bar)
- **Student List**: Shows connected students with status icons
- **Settings**: Access to app settings (future)
- **Status**: Connection status indicator

### 3. Main Content Area
- Tab bar for student devices (existing)
- Code viewer (existing)
- Status bar at bottom (existing)

## New Files to Create

### 1. `src/menu_bar.rs`
Menu bar implementation with File, Students, Help menus.

### 2. `src/panels/mod.rs`
Panels module for organizing UI panels.

### 3. `src/panels/activity_bar.rs`
Sidebar implementation with student list and settings.

### 4. `src/panels/status_bar.rs`
Status bar implementation (optional enhancement).

## Files to Modify

### 1. `src/workspace.rs`
- Integrate menu bar into TitleBar
- Add activity bar to left side
- Update render method to include new components

### 2. `src/main.rs`
- Add new module declarations

## Implementation Steps

### Step 1: Create Menu Bar
- Create `src/menu_bar.rs` with File, Students, Help menus
- Implement menu actions (add student, remove student, quit, etc.)

### Step 2: Create Activity Bar
- Create `src/panels/mod.rs` module file
- Create `src/panels/activity_bar.rs` with student list
- Implement student selection and status display

### Step 3: Update Workspace
- Add menu_bar field to Workspace struct
- Add activity_bar field to Workspace struct
- Update render method to include new components
- Wire up menu actions to workspace methods

### Step 4: Update Main Module
- Add new module declarations in `src/main.rs`

### Step 5: Testing and Polish
- Test menu bar functionality
- Test sidebar student list
- Adjust styling and spacing
- Ensure consistent look with algocode

## Dependencies
- No new dependencies required
- Use existing gpui-component components

## Success Criteria
- Menu bar appears on titlebar with File, Students, Help menus
- Left sidebar shows student list with status indicators
- UI matches algocode's look and feel
- All existing functionality continues to work