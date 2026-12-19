--!strict
local GameData: GameDataType = {};

GameData.Elements = {
	{
		name = "Water",
		depth = 0,
		predecessor = nil,
		color = "#0000AA"
	},
	{
		name = "Fire",
		depth = 0,
		predecessor = nil,
		color = "#AA0000"
	},
	{
		name = "Earth",
		depth = 0,
		predecessor = nil,
		color = "#008000"
	},
	{
		name = "Air",
		depth = 0,
		predecessor = nil,
		color = "#FFFFFF"
	},
	{
		name = "Heart",
		depth = 0,
		predecessor = nil,
		color = "#AA00AA"
	},
	-- 2th level elements
	{
		name = "Tsunami",
		depth = 1,
		predecessor = "Water",
		color = "#0000FF"
	},
	{
		name = "Plasma",
		depth = 1,
		predecessor = "Fire",
		color = "#FF0000"
	},
	{
		name = "Crystal",
		depth = 1,
		predecessor = "Earth",
		color = "#008080"
	},
	{
		name = "Tornado",
		depth = 1,
		predecessor = "Air",
		color = "#FFFFFF"
	},
	{
		name = "Blood",
		depth = 1,
		predecessor = "Heart",
		color = "#FF00FF"
	}
}

export type Element = {
    name: string,
    depth: number,
    predecessor: string?,
    color: string
}

export type ElementData = {
    mult : number,
    power : number,
    clicks : number,
    baseElementMult : string
}

export type SaveFileElements = {
    Water_Mult : number,
    Fire_Mult  : number,
    Earth_Mult : number,
    Air_Mult   : number,
    Hearth_Mult: number,
    --////////////////////////
    Water_Power: number,
    Fire_Power: number,
    Earth_Power: number,
    Air_Power: number,
    Heart_Power: number,

    Tsunami_Power: number,
    Plasma_Power: number,
    Crystal_Power: number,
    Tornado_Power: number,
    Blood_Power: number,
    --/////////////////////////
    Water_Clicks: number,
    Fire_Clicks: number,
    Earth_Clicks: number,
    Air_Clicks: number,
    Heart_Clicks: number,

    Tsunami_Clicks: number,
    Plasma_Clicks: number,
    Crystal_Clicks: number,
    Tornado_Clicks: number,
    Blood_Clicks: number,
}

export type SaveFile = {
    version: number,
    newPlayer: boolean,
    activeElement: string,
    elements: {},
    quests: {}
}

export type GameDataType = {
    Elements: { Element },
    FindElementByName: (string) -> Element?,
    ValidateElement: (string) -> boolean,
    GetElementBase: (string) -> string,
    GetPlayerElementData: (Player, string) -> ElementData,
    GenerateSaveFile: () -> SaveFile,
}

GameData.FindElementByName = function(target: string) : Element?
	for _, v in pairs(GameData.Elements) do
		if v.name == target then
			return v
		end
	end

	return nil
end

GameData.ValidateElement = function(target: string) : boolean
		for _, v in pairs(GameData.Elements) do
			if v.name == target then
				return true
			end
		end

		return false
end

local elementCache = {}
GameData.GetElementBase = function(element: string) : string
	if elementCache[element] then
		return elementCache[element]
	end

	for _, el in pairs(GameData.Elements) do

		if el.name == element then
			local base = el.predecessor

			if not base then
				elementCache[element] = element
				return element
			end

			while GameData.FindElementByName(base).predecessor do
				base = GameData.FindElementByName(base).predecessor
			end

			elementCache[element] = base
			return base
		end

	end

end


GameData.GetPlayerElementData = function(player: Player, element: string) : ElementData
	local elementBase = GameData.GetElementBase(element);

	local PlayerData = player:FindFirstChild("PlayerData")
	local ElementsData = PlayerData.ElementsData;

	local mult = ElementsData:FindFirstChild(elementBase .. "_Mult")
	local power = ElementsData:FindFirstChild(element .. "_Power")
	local clicks = ElementsData:FindFirstChild(element .. "_Clicks")

	return {
		mult = mult.Value,
		power = power.Value,
		clicks = clicks.Value,
		baseElementMult = elementBase,
	}
end

GameData.GenerateSaveFile = function() : SaveFile
	--[[
	SaveFile:

		newPlayer : boolean
		activeElement : string

		Elements
			ElementName_Mult : number
			ElementName_Power : number
			ElementName_Clicks : number

]]
	local elements: SaveFileElements = {}

	for _, element in pairs(GameData.Elements) do
		if element.depth == 0 then
			elements[element.name .. "_Mult"] = 1
		end

		elements[element.name .. "_Power"] = 0
		elements[element.name .. "_Clicks"] = 0
	end

	return {
	    version = 1,
		newPlayer = true,
		activeElement = "None",
		elements = elements,
		quests = {}
	}
end

return GameData
