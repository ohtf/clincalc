// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

import React from "react";
import ReactDOM from "react-dom/client";
import { createTheme, MantineProvider } from "@mantine/core";
import { Notifications } from "@mantine/notifications";
import "@mantine/core/styles.css";
import "@mantine/notifications/styles.css";
import "../../docs/stylesheets/fonts.css";
import App from "./App";
import { ErrorBoundary } from "./ErrorBoundary";
import "./App.css";

const fontFamily = '"Atkinson Hyperlegible Next", system-ui, sans-serif';
const theme = createTheme({
  fontFamily,
  fontFamilyMonospace: '"Atkinson Hyperlegible Mono", monospace',
  headings: { fontFamily },
  fontSizes: { xs: "0.875rem", sm: "0.9375rem" },
  primaryColor: "teal",
  primaryShade: { light: 9, dark: 9 },
  defaultRadius: "sm",
  radius: { lg: "0.625rem" },
});

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <MantineProvider theme={theme} defaultColorScheme="auto">
      <Notifications position="bottom-right" />
      <ErrorBoundary>
        <App />
      </ErrorBoundary>
    </MantineProvider>
  </React.StrictMode>,
);
