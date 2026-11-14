import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App.tsx";
import "@fontsource-variable/geist";
import "./theme.css.ts";
import { themeStore } from "@control-plane/core/theme-store";
import { vpnStore } from "@control-plane/core/vpn-store";

const queryClient = new QueryClient();
void themeStore.start();
void vpnStore.start();

const rootElement = document.getElementById("root");
if (!rootElement) throw new Error("Missing #root element in index.html");

createRoot(rootElement).render(
  <StrictMode>
    <QueryClientProvider client={queryClient}>
      <App themeStore={themeStore} vpnStore={vpnStore} />
    </QueryClientProvider>
  </StrictMode>,
);
