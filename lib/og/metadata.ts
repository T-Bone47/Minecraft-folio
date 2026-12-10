import type { Metadata } from "next";
import { canonicalUrl } from "@/lib/siteMetadata";

export interface PageMetadataInput {
  path: string;
  title: string;
  description: string;
}

/**
 * Shared route-level Open Graph & Twitter metadata without a hardcoded image,
 * allowing Next.js to bind each route's colocated opengraph-image.tsx.
 */
export function pageOgMetadata({ path, title, description }: PageMetadataInput): Metadata {
  const canonical = canonicalUrl(path);
  return {
    title,
    description,
    alternates: canonical ? { canonical } : undefined,
    openGraph: {
      type: "website",
      siteName: "Asish Engineering World",
      locale: "en_US",
      url: canonical,
      title,
      description,
    },
    twitter: {
      card: "summary_large_image",
      title,
      description,
    },
  };
}
