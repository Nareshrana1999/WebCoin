# Build stage for API
FROM node:20-alpine AS api-build
WORKDIR /app
COPY package.json package-lock.json* ./
RUN npm ci || npm install
COPY tsconfig.json ./
COPY src ./src
RUN npm run build

# Runtime stage for API
FROM node:20-alpine AS api-run
WORKDIR /app
ENV NODE_ENV=production
COPY --from=api-build /app/dist ./dist
COPY package.json package-lock.json* ./
RUN npm ci --omit=dev || npm install --omit=dev
EXPOSE 8080
CMD ["node", "dist/index.js"]


