# Frontend - Angular Application

This directory contains the LoopIT frontend, built with Angular.

## Architecture & Style Guide

The frontend follows a modern, explicit, and minimal Angular architecture.  
Simplicity, determinism, and strict typing are prioritized over abstraction.

- **Standalone Components:**  
  This is a **module-free** project. Every component, directive, and pipe **must** be declared with `standalone: true`.  
  Angular modules (`NgModule`) are forbidden.

- **State Management:**  
  **Angular Signals** are the primary mechanism for reactive state management.  
  Avoid third-party state management libraries unless explicitly required and approved.

- **Styling:**  
  Styling must be component-scoped using component-specific style files.  
  Global styles should be minimal and reserved for layout or resets only.

- **Component Design:**  
  Components must be small, focused, and follow the Single Responsibility Principle.  
  Avoid large, state-heavy components.

## Development Rules

1. **Smart vs. Dumb Components:**  
   Clearly separate components that manage state ("smart") from purely presentational components ("dumb").  
   Dumb components must not perform data fetching or state mutations.

2. **Signals Usage:**  
   Signals should be used directly in templates for reactive values.  
   The `@` syntax is preferred and expected where applicable.

3. **Strict Typing:**  
   TypeScript strict mode is mandatory.  
   The use of `any` is forbidden.

4. **Backend Alignment:**  
   Frontend models must **exactly mirror** backend models.  
   - Same field names  
   - Same types  
   - Same optionality  

   No DTO renaming or type divergence is allowed.

5. **Source of Truth:**  
   The backend is the **single source of truth** for domain models.  
   Frontend types exist only to reflect backend contracts.

## Component Library

| Component          | Description                                   | Status      |
| :----------------- | :-------------------------------------------- | :---------- |
| `app-root`         | Main application shell and layout              | Implemented |
| `product-list`     | Displays a list of all products from the API   | Implemented |
| ...                | ...                                           | ...         |

---

*This document serves as the primary context anchor and technical authority for frontend development.*