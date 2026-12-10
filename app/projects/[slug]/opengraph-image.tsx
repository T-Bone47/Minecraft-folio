import ProjectOpenGraphImage, { generateStaticParams } from "@/app/work/[slug]/opengraph-image";
import { siteIdentity } from "@/data/site";

export const alt = `${siteIdentity.name} — technical system case study`;
export const size = { width: 1200, height: 630 };
export const contentType = "image/png";

export { generateStaticParams };
export default ProjectOpenGraphImage;
