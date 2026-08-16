import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "Rust + Next.js Starter",
  description: "A minimal full-stack starter template.",
};

export default function RootLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  );
}
