// Parity check for otserver_find_path_7_6.
//
// `reference` below is the route search of the Tibia 7.6 Open Tibia server
// (Map::getPathTo and AStarNodes in its map.cpp), transcribed onto a grid of
// walk costs: the same limits, the same neighbour order and the same linear
// scans. The Rust library must return exactly the same steps on every map.
//
// Build and run with scripts/parity.sh.
#include "otserver.h"

#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <random>
#include <vector>

namespace {

const int MAX_NODES = 512;
const int MAX_CLOSED = 100;
const int NORMAL_COST = 10;
const int DIAGONAL_COST = 25;

struct Node {
	int x, y, f, g, h;
	Node* parent;
};

int estimate(int x, int y, int goalX, int goalY)
{
	int diagonal = std::min(std::abs(x - goalX), std::abs(y - goalY));
	int straight = std::abs(x - goalX) + std::abs(y - goalY);
	return DIAGONAL_COST * diagonal + NORMAL_COST * (straight - 2 * diagonal);
}

std::vector<uint8_t> reference(const std::vector<uint8_t>& cells, int width, int height,
	int fromX, int fromY, int toX, int toY)
{
	std::vector<uint8_t> steps;
	auto cell = [&](int x, int y) -> int {
		if(x < 0 || y < 0 || x >= width || y >= height){
			return OTSERVER_CELL_BLOCKED;
		}
		return cells[y * width + x];
	};
	if(cell(toX, toY) == OTSERVER_CELL_BLOCKED){
		return steps;
	}

	static Node nodes[MAX_NODES];
	static bool open[MAX_NODES];
	int count = 0;
	auto create = [&]() -> Node* {
		if(count >= MAX_NODES){
			return nullptr;
		}
		open[count] = true;
		return &nodes[count++];
	};

	Node* start = create();
	start->x = toX;
	start->y = toY;
	start->g = 0;
	start->h = estimate(toX, toY, fromX, fromY);
	start->f = start->h;
	start->parent = nullptr;

	static const int neighbours[8][2] = {
		{-1, 0}, {0, 1}, {1, 0}, {0, -1}, {-1, -1}, {1, -1}, {1, 1}, {-1, 1}};

	Node* found = nullptr;
	for(;;){
		int closed = 0;
		for(int i = 0; i < count; ++i){
			if(!open[i]){
				++closed;
			}
		}
		if(closed >= MAX_CLOSED){
			break;
		}

		Node* best = nullptr;
		int bestF = 100000;
		for(int i = 0; i < count; ++i){
			if(nodes[i].f < bestF && open[i]){
				bestF = nodes[i].f;
				best = &nodes[i];
			}
		}
		if(!best){
			return steps;
		}
		if(best->x == fromX && best->y == fromY){
			found = best;
			break;
		}

		for(int i = 0; i < 8; ++i){
			int x = best->x + neighbours[i][0];
			int y = best->y + neighbours[i][1];
			int extra = cell(x, y);
			if(extra == OTSERVER_CELL_BLOCKED){
				continue;
			}
			bool diagonal = std::abs(best->x - x) == std::abs(best->y - y);
			int newG = best->g + (diagonal ? DIAGONAL_COST : NORMAL_COST) + extra;

			Node* neighbour = nullptr;
			for(int k = 0; k < count; ++k){
				if(nodes[k].x == x && nodes[k].y == y){
					neighbour = &nodes[k];
					break;
				}
			}
			if(neighbour){
				if(neighbour->g <= newG){
					continue;
				}
				open[neighbour - nodes] = true;
			}
			else{
				neighbour = create();
				if(!neighbour){
					return std::vector<uint8_t>();
				}
			}
			neighbour->x = x;
			neighbour->y = y;
			neighbour->parent = best;
			neighbour->g = newG;
			neighbour->h = estimate(x, y, fromX, fromY);
			neighbour->f = neighbour->g + neighbour->h;
		}
		open[best - nodes] = false;
	}

	int prevX = fromX, prevY = fromY;
	while(found){
		int dx = found->x - prevX, dy = found->y - prevY;
		prevX = found->x;
		prevY = found->y;
		found = found->parent;
		if(dx == -1 && dy == -1) steps.push_back(6);
		else if(dx == 1 && dy == -1) steps.push_back(7);
		else if(dx == -1 && dy == 1) steps.push_back(4);
		else if(dx == 1 && dy == 1) steps.push_back(5);
		else if(dx == -1) steps.push_back(3);
		else if(dx == 1) steps.push_back(1);
		else if(dy == -1) steps.push_back(0);
		else if(dy == 1) steps.push_back(2);
	}
	return steps;
}

struct Case {
	std::vector<uint8_t> cells;
	int width, height, fromX, fromY, toX, toY;
};

} // namespace

int main()
{
	if(otserver_abi_version() != OTSERVER_ABI_VERSION){
		std::printf("header and library disagree on the interface version\n");
		return 2;
	}

	std::mt19937 rng(76);
	const int CASES = 20000;
	std::vector<Case> cases(CASES);
	for(Case& c : cases){
		c.width = 15 + rng() % 19;
		c.height = 11 + rng() % 23;
		c.cells.resize(c.width * c.height);
		for(uint8_t& cell : c.cells){
			int roll = rng() % 100;
			cell = roll < 25 ? OTSERVER_CELL_BLOCKED : (roll < 35 ? 30 : (roll < 38 ? 60 : 0));
		}
		c.fromX = rng() % c.width;
		c.fromY = rng() % c.height;
		c.toX = rng() % c.width;
		c.toY = rng() % c.height;
		// A server always reports the walker's own position as walkable, and
		// usually with a cost because the walker itself stands there.
		static const uint8_t ownCell[3] = {0, 30, 60};
		c.cells[c.fromY * c.width + c.fromX] = ownCell[rng() % 3];
	}

	std::vector<std::vector<uint8_t>> expected(CASES), actual(CASES);
	auto t0 = std::chrono::steady_clock::now();
	for(int i = 0; i < CASES; ++i){
		const Case& c = cases[i];
		expected[i] = reference(c.cells, c.width, c.height, c.fromX, c.fromY, c.toX, c.toY);
	}
	auto t1 = std::chrono::steady_clock::now();
	std::vector<uint8_t> out(1024);
	int errors = 0;
	for(int i = 0; i < CASES; ++i){
		const Case& c = cases[i];
		int32_t n = otserver_find_path_7_6(c.cells.data(), c.width, c.height,
			c.fromX, c.fromY, c.toX, c.toY, out.data(), (uint32_t)out.size());
		if(n < 0){
			++errors;
		}
		else{
			actual[i].assign(out.begin(), out.begin() + n);
		}
	}
	auto t2 = std::chrono::steady_clock::now();

	int withRoute = 0, different = 0;
	for(int i = 0; i < CASES; ++i){
		if(!expected[i].empty()){
			++withRoute;
		}
		if(actual[i] != expected[i]){
			++different;
		}
	}

	auto micros = [](std::chrono::steady_clock::time_point a, std::chrono::steady_clock::time_point b) {
		return std::chrono::duration<double, std::micro>(b - a).count();
	};
	std::printf("maps %d, with a route %d, different %d, errors %d\n", CASES, withRoute, different, errors);
	std::printf("reference %.1f us per search, library %.1f us per search\n",
		micros(t0, t1) / CASES, micros(t1, t2) / CASES);
	return (different || errors) ? 1 : 0;
}
