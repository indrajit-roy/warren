import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App.tsx";
import "@fontsource-variable/geist";
import "./theme.css.ts";
import { themeStore } from "./theme-store.ts";
import { vpnStore } from "./vpn-store.ts";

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
