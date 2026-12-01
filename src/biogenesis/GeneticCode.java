/* Copyright (C) 2006-2010  Joan Queralt Molina
 * Color Mod (C) 2012-2022  MarcoDBAA
 *
 * This program is free software; you can redistribute it and/or
 * modify it under the terms of the GNU General Public License
 * as published by the Free Software Foundation; either version 2
 * of the License, or (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program; if not, write to the Free Software
 * Foundation, Inc., 51 Franklin Street, Fifth Floor, Boston, MA  02110-1301, USA.
 *
 */
package biogenesis;

import java.awt.Graphics;
import java.awt.Graphics2D;
import java.io.Serializable;
import java.util.List;

import com.google.gson.annotations.Expose;

/**
 * This class implements a full organism's genetic code. A genetic code is
 * composed by a number of genes, a symmetry, optional mirroring, optional children
 * dispersing, maximum life age, and energy needed to reproduce it.
 * 
 * Genes are represented with segments that form the organism's body and are
 * drawn one behind the other. This basic set is repeated symmetry times in one
 * of two possible ways:
 * 
 * If mirroring is not applied, each repetition is rotated so they are distributed
 * in a uniform way around the central (starting) point.
 * 
 * When mirrored, segments are calculated as follows:
 * First, third, fifth and septh repetitions are applied a rotation of
 * 0, 180, 90, 270 degrees respectively.
 * 
 * Second repetition is like the first one with opposite x coordinate.
 * Fourth repetition is like the third one with opposite x coordinate.
 * Sixth repetition is like the fifth one with opposite y coordinate.
 * Eigth repetition is like the septh one with opposite y coordinate.
 */
public class GeneticCode implements Cloneable, Serializable {
	/**
	 * The version of this class
	 */
	private static final long serialVersionUID = Utils.FILE_VERSION;
	/**
	 * Array with the genes. Every gene is represented by symmetry
	 * segments when drawing the organism.
	 */
	@Expose
	protected Gene[] _genes;
	/**
	 * The symmetry used when drawing the organism. Possible values are
	 * 1 - 8. 
	 */
	@Expose
	protected int _symmetry;
	/**
	 * The hox plan used when drawing the organism. Possible values are
	 * 1 - 4. 
	 */
	@Expose
	protected int _hox;
	/**
	 * Mirroring indicates if symmetric segments are drawn in the same
	 * way than the original, only changing their angle, or if they are
	 * drawn like in a mirror. 0 = not mirrored, 1 = mirrored
	 */
	@Expose
	protected int _mirror;
	/**
	 * The mutationrate of this organism. Possible values are
	 * min mutationrate - max mutationrate. 
	 */
	protected int _mutationrate;
	/**
	 * The clonerate of this organism. Possible values are
	 * min clonerate - max clonerate. 
	 */
	protected int _clonerate;
	/**
	 * The home X % coordinate of this organism. Possible values are
	 * -1 (birth coordinates will be used) or 0 - 100 
	 */
	protected double _homeX;
	/**
	 * The home Y % coordinate of this organism. Possible values are
	 * -1 (birth coordinates will be used) or 0 - 100 
	 */
	protected double _homeY;
	/**
	 * The base1 X % coordinate of this organism. Possible values are
	 * -1 (base is not used) or 0 - 100 
	 */
	protected double _base1X;
	/**
	 * The base1 Y % coordinate of this organism. Possible values are
	 * -1 (base is not used) or 0 - 100 
	 */
	protected double _base1Y;
	/**
	 * The base2 X % coordinate of this organism. Possible values are
	 * -1 (base is not used) or 0 - 100 
	 */
	protected double _base2X;
	/**
	 * The base2 Y % coordinate of this organism. Possible values are
	 * -1 (base is not used) or 0 - 100 
	 */
	protected double _base2Y;
	/**
	 * The seasons of the summer segments. Possible values are
	 * 0, 2 or 4. 
	 */
	protected int _activity;
	/**
	 * If the number of genes, the symmetry or the mirroring changed, the clade has to be updated.
	 */
	protected int _updateClade;
	/**
	 * Version of the plague. Possible values are
	 * true and false.
	 */
	protected boolean _plague;
	/**
	 * Indicates if children will be placed moving towards the same
	 * direction than the father or to a different direction to move
	 * away.
	 */
	protected boolean _disperseChildren;
	/**
	 * Indicates if parents attack children and children attack parents.
	 */
	protected boolean _generationBattle;
	/**
	 * Indicates if siblings battle each other.
	 */
	protected boolean _siblingBattle;
	/**
	 * Indicates if organism will heal other altruist organisms or remove their infections.
	 * Altruists will not attack these segments.
	 */
	protected boolean _altruist;
	/**
	 * Indicates if organism will heal related organisms or remove their infections.
	 */
	protected boolean _familial;
	/**
	 * Indicates if organisms with rose segments are social towards other organisms with rose segments,
	 * if both rose segments have the same length or theta value.
	 */
	protected boolean _social;
	/**
	 * Indicates if organisms with rose segments are peaceful towards other organisms with rose segments.
	 */
	protected boolean _peaceful;
	/**
	 * Indicates if organisms with teal segments will move around the world.
	 * Passive organisms only move, when they are touched.
	 */
	protected boolean _passive;
	/**
	 * Indicates if passive organisms with cyan segments will rotate clockwise or counter-clockwise
	 */
	protected boolean _clockwise;
	/**
	 * Modifies the function of drift, modified ones can use reactions.
	 */
	protected boolean _modifiesdrift;
	/**
	 * Modifies the function of pink
	 */
	protected boolean _modifiespink;
	/**
	 * Modifies the function of maroon
	 */
	protected int _modifiesmaroon;
	/**
	 * Modifies the function of enhanced cream 
	 */
	protected int _modifiescream;
	/**
	 * Modifies the function of crimson
	 */
	protected int _modifiescrimson;
	/**
	 * Modifies the function of spore
	 */
	protected int _modifiesspore;
	/**
	 * Modifies the function of spore further
	 */
	protected int _adaptspore;
	/**
	 * Modifies the function of dark/black
	 */
	protected int _modifiesblack;
	/**
	 * Modifies the function of dark/black further
	 */
	protected int _adaptblack;
	/**
	 * Modifies the function of lilac
	 */
	protected boolean _modifieslilac;
	/**
	 * Modifies the function of fallow
	 */
	protected int _modifiesfallow;
	/**
	 * Modifies the function of sky
	 */
	protected boolean _modifiessky;
	/**
	 * Modifies the function of leaf
	 */
	protected boolean _modifiesleaf;
	/**
	 * Indicates if a Hox4 autotroph will boost or not
	 */
	protected boolean _hox4boost;
	/**
	 * Indicates if organisms will always retain half of their energy if they reproduce.
	 */
	protected boolean _selfish;
	/**
	 * Generation number
	 */
	protected int _generation;
	/**
	 * Identification number of this organisms clade.
	 */
	@Expose
	protected String _cladeID;
	// Getters
	/**
	 * Returns the symmetry applied to organisms with this genetic code
	 * 
	 * @return  a value of 1 - 8.
	 */
	public int getSymmetry() {
		return _symmetry;
	}
	/**
	 * Returns the hox plan applied to organisms with this genetic code
	 * 
	 * @return  a value of 1 - 4.
	 */
	public int getHox() {
		return _hox;
	}
	/**
	 * Returns if mirroring is applied to organisms with this genetic code
	 * 
	 * @return  0 if no mirroring is applied, 1 if mirroring is applied.
	 */
	public int getMirror() {
		return _mirror;
	}
	/**
	 * Returns the mutationrate applied to organisms with this genetic code
	 * 
	 * @return  a value of min mutationrate - max mutationrate.
	 */
	public int getMutationrate() {
		return _mutationrate;
	}
	/**
	 * Returns the clonerate applied to organisms with this genetic code
	 * 
	 * @return  a value of min clonerate - max clonerate.
	 */
	public int getClonerate() {
		return _clonerate;
	}
	/**
	 * Returns the home X % coordinate applied to organisms with this genetic code
	 * 
	 * @return  a value of -1 or 0 - 100
	 */
	public double getHomeX() {
		return _homeX;
	}
	/**
	 * Returns the home Y % coordinate applied to organisms with this genetic code
	 * 
	 * @return  a value of -1 or 0 - 100
	 */
	public double getHomeY() {
		return _homeY;
	}
	/**
	 * Returns the base1 X % coordinate applied to organisms with this genetic code
	 * 
	 * @return  a value of -1 or 0 - 100
	 */
	public double getBase1X() {
		return _base1X;
	}
	/**
	 * Returns the base1 Y % coordinate applied to organisms with this genetic code
	 * 
	 * @return  a value of -1 or 0 - 100
	 */
	public double getBase1Y() {
		return _base1Y;
	}
	/**
	 * Returns the base2 X % coordinate applied to organisms with this genetic code
	 * 
	 * @return  a value of -1 or 0 - 100
	 */
	public double getBase2X() {
		return _base2X;
	}
	/**
	 * Returns the base2 Y % coordinate applied to organisms with this genetic code
	 * 
	 * @return  a value of -1 or 0 - 100
	 */
	public double getBase2Y() {
		return _base2Y;
	}
	/**
	 * Returns the season activity applied to organisms with this genetic code
	 * 
	 * @return  a value of 0, 2 or 4.
	 */
	public int getActivity() {
		return _activity;
	}
	/**
	 * Returns if the clade needs to be updated
	 * 
	 * @return  true or false.
	 */
	public int getUpdateClade() {
		return _updateClade;
	}
	/**
	 * Returns the plague version applied to organisms with this genetic code
	 * 
	 * @return  true or false.
	 */
	public boolean getPlague() {
		return _plague;
	}
	/**
	 * Returns if organisms with this genetic code will disperse their children or not.
	 * 
	 * @return  true if the organism disperses its children, false otherwise.
	 */
	public boolean getDisperseChildren() {
		return _disperseChildren;
	}
	/**
	 * Returns if organisms with this genetic code will attack their parents and children.
	 * 
	 * @return  true if the organism attacks its parent and children, false otherwise.
	 */
	public boolean getGenerationBattle() {
		return _generationBattle;
	}
	/**
	 * Returns if organisms with this genetic code will attack their siblings.
	 * 
	 * @return  true if the organism attacks its siblings, false otherwise.
	 */
	public boolean getSiblingBattle() {
		return _siblingBattle;
	}
	/**
	 * Returns if organisms with this genetic code will be altruistic or not.
	 * 
	 * @return  true if the organism is altruistic, false otherwise.
	 */
	public boolean getAltruist() {
		return _altruist;
	}
	/**
	 * Returns if organisms with this genetic code will be familial or not.
	 * 
	 * @return  true if the organism is familial, false otherwise.
	 */
	public boolean getFamilial() {
		return _familial;
	}
	/**
	 * Returns if organisms with this genetic code will be social or not.
	 * 
	 * @return  true if the organism is social, false otherwise.
	 */
	public boolean getSocial() {
		return _social;
	}
	/**
	 * Returns if organisms with this genetic code will be peaceful or not.
	 * 
	 * @return  true if the organism is peaceful, false otherwise.
	 */
	public boolean getPeaceful() {
		return _peaceful;
	}
	/**
	 * Returns if organisms with this genetic code will be passive or not.
	 * 
	 * @return  true if the organism is passive, false otherwise.
	 */
	public boolean getPassive() {
		return _passive;
	}
	/**
	 * Returns if organisms with this genetic code will turn clockwise or not.
	 * 
	 * @return  true if the organism turns clockwise, false otherwise.
	 */
	public boolean getClockwise() {
		return _clockwise;
	}
	/**
	 * Returns if the function of drift is modified or not.
	 * 
	 * @return  true if the function of drift is modified, false otherwise.
	 */
	public boolean getModifiesdrift() {
		return _modifiesdrift;
	}
	/**
	 * Returns if the function of pink is modified or not.
	 * 
	 * @return  true if the function of pink is modified, false otherwise.
	 */
	public boolean getModifiespink() {
		return _modifiespink;
	}
	/**
	 * Returns the specialization of maroon
	 * 
	 * @return  a value of 0 - 10.
	 */
	public int getModifiesmaroon() {
		return _modifiesmaroon;
	}
	/**
	 * Returns the specialization of enhanced parasites
	 * 
	 * @return  a value of 1 - 3.
	 */
	public int getModifiescream() {
		return _modifiescream;
	}
	/**
	 * Returns the specialization of crimson
	 * 
	 * @return  a value of 0 - 3.
	 */
	public int getModifiescrimson() {
		return _modifiescrimson;
	}
	/**
	 * Returns the specialization of spores
	 * 
	 * @return  a value of 1 - 12.
	 */
	public int getModifiesspore() {
		return _modifiesspore;
	}
	/**
	 * Returns the further specialization of spores
	 * 
	 * @return  a value of 1 - 70.
	 */
	public int getAdaptspore() {
		return _adaptspore;
	}
	/**
	 * Returns the version of black
	 * 
	 * @return  a value of 1 - 6.
	 */
	public int getModifiesblack() {
		return _modifiesblack;
	}
	/**
	 * Returns the further specialization of black
	 * 
	 * @return  a value of 1 - 25.
	 */
	public int getAdaptblack() {
		return _adaptblack;
	}
	/**
	 * Returns if the function of lilac is modified or not.
	 * 
	 * @return  true if the function of lilac is modified, false otherwise.
	 */
	public boolean getModifieslilac() {
		return _modifieslilac;
	}
	/**
	 * Returns the specialization of fallow
	 * 
	 * @return  a value of 1 - 4.
	 */
	public int getModifiesfallow() {
		return _modifiesfallow;
	}
	/**
	 * Returns if the function of sky is modified or not.
	 * 
	 * @return  true if the function of sky is modified, false otherwise.
	 */
	public boolean getModifiessky() {
		return _modifiessky;
	}
	/**
	 * Returns if the function of leaf is modified or not.
	 * 
	 * @return  true if the function of leaf is modified, false otherwise.
	 */
	public boolean getModifiesleaf() {
		return _modifiesleaf;
	}
	/**
	 * Returns if Hox4 is boosted or not.
	 * 
	 * @return  true if Hox4 is boosted, false otherwise.
	 */
	public boolean getHox4boost() {
		return _hox4boost;
	}
	/**
	 * Returns if organisms with this genetic code will always retain half of their energy if they reproduce or not.
	 * 
	 * @return  true if the organism retains half of its energy, false otherwise.
	 */
	public boolean getSelfish() {
		return _selfish;
	}
	/**
	 * Returns the generation number of this organism.
	 * 
	 * @return  The generation number of this organism.
	 */
	public int getGeneration() {
		return _generation;
	}
	/**
	 * Returns the identification number of this organisms clade.
	 * 
	 * @return  The identification number of this organisms clade.
	 */
	public String getcladeID() {
		return _cladeID;
	}
	/**
	 * Return a reference to a gene.
	 * 
	 * @param i  The index of the gene in the genetic code.
	 * @return  A reference to the gene
	 */
	public Gene getGene(int i) {
		return _genes[i];
	}
	/**
	 * Return the number of genes of this code
	 * 
	 * @return  The number of genes
	 */
	public int getNGenes() {
		return _genes.length;
	}
	/**
	 * Gives mirror a random value (0 or 1)
	 */
	private void randomMirror() {
		_mirror = Utils.random.nextInt(2);
	}
	/**
	 * Gives symmetry a random value (1 - 8)
	 */
	private void randomSymmetry() {
		_symmetry = Utils.random.nextInt(8)+1;
	}
	/**
	 * Gives hox a random value (1 - 4)
	 */
	private void randomHox() {
		_hox = Utils.random.nextInt(4)+1;
	}

	/**
	 * Gives mutationrate a random value (min mutationrate - max mutationrate)
	 */
	private void randomMutationrate() {
		_mutationrate = Utils.random.nextInt(Utils.MAX_MUTATION_RATE - Utils.MIN_MUTATION_RATE + 1) + Utils.MIN_MUTATION_RATE;
	}
	/**
	 * Gives mutationrate a random value (old mutationrate - max mutationrate)
	 */
	private void increaseMutationrate() {
		if (_mutationrate < Utils.MAX_MUTATION_RATE) {
			_mutationrate = Utils.random.nextInt(Utils.MAX_MUTATION_RATE - _mutationrate + 1) + _mutationrate;
		}
	}
	/**
	 * Gives mutationrate a random value (min mutationrate - old mutationrate)
	 */
	private void decreaseMutationrate() {
		if (_mutationrate > Utils.MIN_MUTATION_RATE) {
			_mutationrate = Utils.random.nextInt(_mutationrate - Utils.MIN_MUTATION_RATE + 1) + Utils.MIN_MUTATION_RATE;
		}
	}
	/**
	 * Gives clonerate a random value (min clonerate - max clonerate)
	 */
	private void randomClonerate() {
		_clonerate = Utils.random.nextInt(Utils.MAX_CLONE_RATE - Utils.MIN_CLONE_RATE + 1) + Utils.MIN_CLONE_RATE;
	}
	/**
	 * Gives clonerate a random value (old clonerate - max clonerate)
	 */
	private void increaseClonerate() {
		if (_clonerate < Utils.MAX_CLONE_RATE) {
			_clonerate = Utils.random.nextInt(Utils.MAX_CLONE_RATE - _clonerate + 1) + _clonerate;
		}
	}
	/**
	 * Gives clonerate a random value (min clonerate - old clonerate)
	 */
	private void decreaseClonerate() {
		if (_clonerate > Utils.MIN_CLONE_RATE) {
			_clonerate = Utils.random.nextInt(_clonerate - Utils.MIN_CLONE_RATE + 1) + Utils.MIN_CLONE_RATE;
		}
	}
	/**
	 * Gives home X % coordinate a random value (-1 or 0 - 100)
	 */
	private void randomHomeX() {
		if (Utils.random.nextBoolean()) {
			_homeX = -1;
		} else {
			_homeX = Utils.random.nextDouble() * 100.0;
		}
	}
	/**
	 * Gives home Y % coordinate a random value (-1 or 0 - 100)
	 */
	private void randomHomeY() {
		if (Utils.random.nextBoolean()) {
			_homeY = -1;
		} else {
			_homeY = Utils.random.nextDouble() * 100.0;
		}
	}
	/**
	 * Gives base1 X % coordinate a random value (-1 or 0 - 100)
	 */
	private void randomBase1X() {
		if (Utils.random.nextInt(4)<1) {
			_base1X = -1;
		} else {
			_base1X = Utils.random.nextDouble() * 100.0;
		}
	}
	/**
	 * Gives base1 Y % coordinate a random value (-1 or 0 - 100)
	 */
	private void randomBase1Y() {
		if (Utils.random.nextInt(4)<1) {
			_base1Y = -1;
		} else {
			_base1Y = Utils.random.nextDouble() * 100.0;
		}
	}
	/**
	 * Gives base2 X % coordinate a random value (-1 or 0 - 100)
	 */
	private void randomBase2X() {
		if (Utils.random.nextInt(7)<1) {
			_base2X = -1;
		} else {
			_base2X = Utils.random.nextDouble() * 100.0;
		}
	}
	/**
	 * Gives base2 Y % coordinate a random value (-1 or 0 - 100)
	 */
	private void randomBase2Y() {
		if (Utils.random.nextInt(7)<1) {
			_base2Y = -1;
		} else {
			_base2Y = Utils.random.nextDouble() * 100.0;
		}
	}
	/**
	 * Increases home X % coordinate by a maximum of 1%
	 */
	private void increaseHomeX() {
		_homeX = _homeX + Utils.random.nextDouble();
	}
	/**
	 * Increases home Y % coordinate by a maximum of 1%
	 */
	private void increaseHomeY() {
		_homeY = _homeY + Utils.random.nextDouble();
	}
	/**
	 * Increases base1 X % coordinate by a maximum of 1%
	 */
	private void increaseBase1X() {
		_base1X = _base1X + Utils.random.nextDouble();
	}
	/**
	 * Increases base1 Y % coordinate by a maximum of 1%
	 */
	private void increaseBase1Y() {
		_base1Y = _base1Y + Utils.random.nextDouble();
	}
	/**
	 * Increases base2 X % coordinate by a maximum of 1%
	 */
	private void increaseBase2X() {
		_base2X = _base2X + Utils.random.nextDouble();
	}
	/**
	 * Increases base2 Y % coordinate by a maximum of 1%
	 */
	private void increaseBase2Y() {
		_base2Y = _base2Y + Utils.random.nextDouble();
	}
	/**
	 * Decreases home X % coordinate by a maximum of 1%
	 */
	private void decreaseHomeX() {
		_homeX = _homeX - Utils.random.nextDouble();
	}
	/**
	 * Decreases home Y % coordinate by a maximum of 1%
	 */
	private void decreaseHomeY() {
		_homeY = _homeY - Utils.random.nextDouble();
	}
	/**
	 * Decreases base1 X % coordinate by a maximum of 1%
	 */
	private void decreaseBase1X() {
		_base1X = _base1X - Utils.random.nextDouble();
	}
	/**
	 * Decreases base1 Y % coordinate by a maximum of 1%
	 */
	private void decreaseBase1Y() {
		_base1Y = _base1Y - Utils.random.nextDouble();
	}
	/**
	 * Decreases base2 X % coordinate by a maximum of 1%
	 */
	private void decreaseBase2X() {
		_base2X = _base2X - Utils.random.nextDouble();
	}
	/**
	 * Decreases base2 Y % coordinate by a maximum of 1%
	 */
	private void decreaseBase2Y() {
		_base2Y = _base2Y - Utils.random.nextDouble();
	}
	/**
	 * Gives activity a random value (0, 2 or 4)
	 */
	private void randomActivity() {
		_activity = Utils.random.nextInt(3) * 2;
	}
	/**
	 * Create a random genes array making sure that there will be more or equal than
	 * 1 and less or equal than the initial complexity value.
	 * It needs symmetry to have a valid value. 
	 */
	private void randomGenes() {
		int nSegments = (1 + Utils.random.nextInt(Utils.INITIAL_COMPLEXITY)) * _symmetry; // 1 - Initial complexity value
		if (nSegments % _symmetry != 0)
		    nSegments += (_symmetry - (nSegments % _symmetry));
		int nGenes = nSegments / _symmetry;
		_genes = new Gene[nGenes];
		for (int i=0; i<nGenes; i++) {
			_genes[i] = new Gene();
			_genes[i].randomize();
			if (Utils.random.nextBoolean()) {
				_genes[i].setBranch(-1);
			} else {
				_genes[i].setBranch(Utils.random.nextInt(i+1));
			}
			if (Utils.random.nextBoolean()) {
				if (Utils.random.nextBoolean()) {
					if (Utils.random.nextBoolean()) {
						_genes[i].setStack(1);
					} else {
						_genes[i].setStack(2);
					}
				} else {
					if (Utils.random.nextBoolean()) {
						_genes[i].setStack(-1);
					} else {
						_genes[i].setStack(-2);
					}
				}
			} else {
				_genes[i].setStack(0);
			}
			if (Utils.random.nextBoolean()) {
				_genes[i].setFold(Utils.random.nextInt(6)+1);
			} else {
				_genes[i].setFold(0);
			}
			_genes[i].setChiral((Utils.random.nextInt(4)*2)-3);
			if (Utils.random.nextBoolean()) {
				if (Utils.random.nextBoolean()) {
					if (Utils.random.nextBoolean()) {
						if (Utils.random.nextBoolean()) {
							_genes[i].setRadial(0);
						} else {
							_genes[i].setRadial(90);
						}
					} else {
						if (Utils.random.nextBoolean()) {
							_genes[i].setRadial(120);
						} else {
							_genes[i].setRadial(135);
						}
					}
				} else {
					if (Utils.random.nextBoolean()) {
						if (Utils.random.nextBoolean()) {
							_genes[i].setRadial(180);
						} else {
							_genes[i].setRadial(240);
						}
					} else {
						if (Utils.random.nextBoolean()) {
							_genes[i].setRadial(270);
						} else {
							_genes[i].setRadial(360);
						}
					}
				}
			} else {
				_genes[i].setRadial(Utils.random.nextInt(361));
			}
		}
	}
	/**
	 * Gives plague version a random value (true or false)
	 */
	private void randomPlague() {
		_plague = Utils.random.nextBoolean();
	}
	/**
	 * Decide randomly if organisms with this genetic code will try to
	 * disperse their children or not.
	 */
	private void randomDisperseChildren() {
		_disperseChildren =  Utils.random.nextBoolean();
	}
	/**
	 * Decide randomly if organisms with this genetic code will
	 * attack their parents and children or not.
	 */
	private void randomGenerationBattle() {
		_generationBattle =  Utils.random.nextBoolean();
	}
	/**
	 * Decide randomly if organisms with this genetic code will
	 * attack their siblings or not.
	 */
	private void randomSiblingBattle() {
		_siblingBattle =  Utils.random.nextBoolean();
	}
	/**
	 * Decide randomly if organisms with this genetic code will be
	 * altruistic or not.
	 */
	private void randomAltruist() {
		_altruist =  Utils.random.nextBoolean();
	}
	/**
	 * Decide randomly if organisms with this genetic code will be
	 * familial or not.
	 */
	private void randomFamilial() {
		_familial =  Utils.random.nextBoolean();
	}
	/**
	 * Decide randomly if organisms with this genetic code will be
	 * social or not.
	 */
	private void randomSocial() {
		_social =  Utils.random.nextBoolean();
	}
	/**
	 * Decide randomly if organisms with this genetic code will be
	 * peaceful or not.
	 */
	private void randomPeaceful() {
		_peaceful =  Utils.random.nextBoolean();
	}
	/**
	 * Decide randomly if organisms with this genetic code will be
	 * passive or not.
	 */
	private void randomPassive() {
		_passive =  Utils.random.nextBoolean();
	}
	/**
	 * Decide randomly if organisms with this genetic code will turn
	 * clockwise or not.
	 */
	private void randomClockwise() {
		_clockwise =  Utils.random.nextBoolean();
	}
	/**
	 * Decide randomly if the function of drift is modified or not.
	 */
	private void randomModifiesdrift() {
		_modifiesdrift =  Utils.random.nextBoolean();
	}
	/**
	 * Decide randomly if the function of pink is modified or not.
	 */
	private void randomModifiespink() {
		_modifiespink =  Utils.random.nextBoolean();
	}
	/**
	 * Gives modifiesmaroon a random value (0 - 10)
	 */
	private void randomModifiesmaroon() {
		if (Utils.random.nextInt(3) == 0) {
			_modifiesmaroon = 10;
		} else {
			_modifiesmaroon = Utils.random.nextInt(10);
		}
	}
	/**
	 * Gives modifiescream a random value (1 - 3)
	 */
	private void randomModifiescream() {
		_modifiescream = Utils.random.nextInt(3)+1;
	}
	/**
	 * Gives modifiescrimson a random value (0 - 3)
	 */
	private void randomModifiescrimson() {
		_modifiescrimson = Utils.random.nextInt(4);
	}
	/**
	 * Gives modifiesspore a random value (1 - 12)
	 */
	private void randomModifiesspore() {
		_modifiesspore = Utils.random.nextInt(12)+1;
	}
	/**
	 * Gives adaptspore a random value (1 - 70)
	 */
	private void randomAdaptspore() {
		_adaptspore = Utils.random.nextInt(70)+1;
	}
	/**
	 * Gives modifiesblack a random value (1 - 6)
	 */
	private void randomModifiesblack() {
		_modifiesblack = Utils.random.nextInt(6)+1;
	}
	/**
	 * Gives adaptblack a random value (1 - 25)
	 */
	private void randomAdaptblack() {
		_adaptblack = Utils.random.nextInt(25)+1;
	}
	/**
	 * Decide randomly if the function of lilac is modified or not.
	 */
	private void randomModifieslilac() {
		_modifieslilac =  Utils.random.nextBoolean();
	}
	/**
	 * Gives modifiesfallow a random value (1 - 4)
	 */
	private void randomModifiesfallow() {
		_modifiesfallow = Utils.random.nextInt(4)+1;
	}
	/**
	 * Decide randomly if the function of sky is modified or not.
	 */
	private void randomModifiessky() {
		_modifiessky =  Utils.random.nextBoolean();
	}
	/**
	 * Decide randomly if the function of leaf is modified or not.
	 */
	private void randomModifiesleaf() {
		_modifiesleaf =  Utils.random.nextBoolean();
	}
	/**
	 * Decide randomly if Hox4 is boosted or not.
	 */
	private void randomHox4boost() {
		_hox4boost =  Utils.random.nextBoolean();
	}
	/**
	 * Decide randomly if organisms with this genetic code will always retain half of their energy if they reproduce or not.
	 */
	private void randomSelfish() {
		_selfish =  Utils.random.nextBoolean();
	}
	/**
	 * Creates a new random genetic code.
	 */
	public GeneticCode() {
		randomMirror(); 
		randomSymmetry();
		randomHox();
		randomGenes();
		randomMutationrate();
		randomClonerate();
		randomHomeX();
		randomHomeY();
		randomBase1X();
		randomBase1Y();
		randomBase2X();
		randomBase2Y();
		randomActivity();
		randomModifiesmaroon();
		randomModifiescream();
		randomModifiescrimson();
		randomModifiesfallow();
		randomModifiesspore();
		randomAdaptspore();
		randomModifiesblack();
		randomAdaptblack();
		randomPlague();
		randomDisperseChildren();
		randomGenerationBattle();
		randomSiblingBattle();
		randomAltruist();
		randomFamilial();
		randomSocial();
		randomPeaceful();
		randomPassive();
		randomClockwise();
		randomModifiesdrift();
		randomModifiespink();
		randomModifieslilac();
		randomModifiessky();
		randomModifiesleaf();
		randomHox4boost();
		randomSelfish();
	}	
	/**
	 * Creates a genetic code given its content.
	 * No check about the validity of the information is done.
	 * 
	 * @param genes  A list containing the genes
	 * @param symmetry  The symmetry that an organism with this genetic code will have.
	 * @param hox  The hox plan that an organism with this genetic code will have.
	 * @param mirror  0 if the organism won't be mirrored, 1 if it will.
	 * @param mutationrate  The mutationrate that an organism with this genetic code will have.
	 * @param clonerate  The clonerate that an organism with this genetic code will have.
	 * @param homeX  The X % coordinate that an organism with this genetic code will have.
	 * @param homeY  The Y % coordinate that an organism with this genetic code will have.
	 * @param base1X  The X % coordinate that an organism with this genetic code will have.
	 * @param base1Y  The Y % coordinate that an organism with this genetic code will have.
	 * @param base2X  The X % coordinate that an organism with this genetic code will have.
	 * @param base2Y  The Y % coordinate that an organism with this genetic code will have.
	 * @param activity  The summer activity that an organism with this genetic code will have.
	 * @param modifiesmaroon The specialization of maroon.
	 * @param modifiescream The specialization of an enhanced parasite.
	 * @param modifiescrimson The specialization of crimson.
	 * @param modifiesfallow The specialization of fallow. 
	 * @param modifiesspore The specialization of spores.
	 * @param adaptspore The further specialization of spores.
	 * @param modifiesblack The version of black.
	 * @param adaptblack The further specialization of black.
	 * @param plague  The plague version that an organism with this genetic code will have.
	 * @param disperseChildren  true if the organism will disperse its children.
	 * @param generationBattle  true if the organism attacks its parent and children.
	 * @param siblingBattle  true if the organism attacks its siblings.
	 * @param altruist  true if the organism is an altruist.
	 * @param familial  true if the organism is familial.
	 * @param social  true if the organism is social.
	 * @param peaceful  true if the organism is peaceful.
	 * @param passive  true if the organism is passive.
	 * @param clockwise  true if the organism turns clockwise.
	 * @param modifiesdrift  true if the function of drift is modified.
	 * @param modifiespink  true if the function of pink is modified.
	 * @param modifieslilac  true if the function of lilac is modified.
	 * @param modifiessky  true if the function of sky is modified.
	 * @param modifiesleaf  true if the function of leaf is modified.
	 * @param hox4boost  true if Hox4 is boosted.
	 * @param selfish  true if the organism retains half of its energy if it reproduces.
	 */
	public GeneticCode(List<Gene> genes, int symmetry, int hox, int mirror, int mutationrate, int clonerate, double homeX, double homeY, double base1X, double base1Y,
		double base2X, double base2Y, int activity, int modifiesmaroon, int modifiescream, int modifiescrimson, int modifiesfallow, int modifiesspore, int adaptspore,
		int modifiesblack, int adaptblack, boolean plague, boolean disperseChildren, boolean generationBattle, boolean siblingBattle, boolean altruist, boolean familial,
		boolean social, boolean peaceful, boolean passive, boolean clockwise, boolean modifiesdrift, boolean modifiespink, boolean modifieslilac, boolean modifiessky,
		boolean modifiesleaf, boolean hox4boost, boolean selfish) {
		int nGenes = genes.size();
		_genes = new Gene[nGenes];
		genes.toArray(_genes);
		_mirror = mirror;
		_symmetry = symmetry;
		_hox = hox;
		_mutationrate = mutationrate;
		_clonerate = clonerate;
		_homeX = homeX;
		_homeY = homeY;
		_base1X = base1X;
		_base1Y = base1Y;
		_base2X = base2X;
		_base2Y = base2Y;
		_activity = activity;
		_modifiesmaroon = modifiesmaroon;
		_modifiescream = modifiescream;
		_modifiescrimson = modifiescrimson;
		_modifiesfallow = modifiesfallow;
		_modifiesspore = modifiesspore;
		_adaptspore = adaptspore;
		_modifiesblack = modifiesblack;
		_adaptblack = adaptblack;
		_plague = plague;
		_disperseChildren = disperseChildren;
		_generationBattle = generationBattle;
		_siblingBattle = siblingBattle;
		_altruist = altruist;
		_familial = familial;
		_social = social;
		_peaceful = peaceful;
		_passive = passive;
		_clockwise = clockwise;
		_modifiesdrift = modifiesdrift;
		_modifiespink = modifiespink;
		_modifieslilac = modifieslilac;
		_modifiessky = modifiessky;
		_modifiesleaf = modifiesleaf;
		_hox4boost = hox4boost;
		_selfish = selfish;
	}
	/**
	 * Creates a new genetic code based on the father genetic code but
	 * applying random mutations to it.
	 * 
	 * @param parentCode  The genetic code that this code will be based on.
	 */
	public GeneticCode(GeneticCode parentCode) {
		int i,j;
		int addedGene = -1;
		int removedGene = -1;
		int clonedGene = 0;
		int nGenes;
		boolean randomLength;
		boolean randomTheta;
		boolean randomBranch;
		boolean repairBranch = false;
		boolean randomStack;
		boolean randomFold;
		boolean randomChiral;
		boolean randomRadial;
		boolean randomredReaction;
		boolean randomgreenReaction;
		boolean randomblueReaction;
		boolean randomplagueReaction;
		boolean randomscourgeReaction;
		boolean randomwhiteReaction;
		boolean randomgrayReaction;
		boolean randomsilverReaction;
		boolean randomdefaultReaction;
		boolean randomconsumerReaction;
		boolean randomplantReaction;
		boolean randommagentaReaction;
		boolean randomroseReaction;
		boolean randompinkReaction;
		boolean randomcoralReaction;
		boolean randomorangeReaction;
		boolean randombarkReaction;
		boolean randomivyReaction;
		boolean randomvioletReaction;
		boolean randomvirusReaction;
		boolean randommaroonReaction;
		boolean randomcrimsonReaction;
		boolean randomoliveReaction;
		boolean randommintReaction;
		boolean randomlavenderReaction;
		boolean randomcreamReaction;
		boolean randomspikeReaction;
		boolean randomfallowReaction;
		boolean randomlightblueReaction;
		boolean randomochreReaction;
		boolean randomskyReaction;
		boolean randomlilacReaction;
		boolean randomfireReaction;
		boolean randomlightbrownReaction;
		boolean randomgreenbrownReaction;
		boolean randombrownReaction;
		boolean randomiceReaction;
		boolean randombrokenReaction;
		boolean randomsickReaction;
		boolean randomfriendReaction;
		boolean randomColor;
		
		_mutationrate = parentCode.getMutationrate();
		if (Utils.randomMutation()) {
			// mutate mutation rate
			if (Utils.random.nextInt(10) < 1) {
				// large change
				if (Utils.random.nextBoolean()) {
                	// increase
					increaseMutationrate();
				} else {
					// decrease
					decreaseMutationrate();
				}
			} else {
				// small change
                if (Utils.random.nextBoolean()) {
                	// increase
                	_mutationrate = _mutationrate + Utils.random.nextInt(2)+1;
				} else {
					// decrease
					_mutationrate = _mutationrate - Utils.random.nextInt(2)-1;
				}
			}
		}
		// check if organism is inside allowed mutation rates
		if (_mutationrate > Utils.MAX_MUTATION_RATE) {
			_mutationrate = Utils.MAX_MUTATION_RATE;
		} else {
			if (_mutationrate < Utils.MIN_MUTATION_RATE) {
				_mutationrate = Utils.MIN_MUTATION_RATE;
			}
		}
		_clonerate = parentCode.getClonerate();
		if (Utils.randomMutation()) {
			// mutate clone rate
			if (Utils.random.nextInt(10) < 1) {
				// large change
				if (Utils.random.nextBoolean()) {
                	// increase
					increaseClonerate();
				} else {
					// decrease
					decreaseClonerate();
				}
			} else {
				// small change
                if (Utils.random.nextBoolean()) {
                	// increase
                	_clonerate = _clonerate + 1;
				} else {
					// decrease
					_clonerate = _clonerate - 1;
				}
			}
		}
		// check if organism is inside allowed clone rates
		if (_clonerate > Utils.MAX_CLONE_RATE) {
			_clonerate = Utils.MAX_CLONE_RATE;
		} else {
			if (_clonerate < Utils.MIN_CLONE_RATE) {
				_clonerate = Utils.MIN_CLONE_RATE;
			}
		}
		_homeX = parentCode.getHomeX();
		if (Utils.coordinateMutation()) {
			// mutate homeX
			if (Utils.random.nextInt(10) < 1) {
				// large random change
				randomHomeX();
			} else {
				if (_homeX >= 0) {
					if (Utils.random.nextBoolean()) {
	                	// increase
						increaseHomeX();
					} else {
						// decrease
						decreaseHomeX();
					}
				}
			}
		}
		// check if organism is inside allowed homeX % coordinates
		if (_homeX != -1) {
			if (_homeX > 100) {
				_homeX = 100;
			} else {
				if (_homeX < 0) {
					_homeX = 0;
				}
			}
		}
		_homeY = parentCode.getHomeY();
		if (Utils.coordinateMutation()) {
			// mutate homeY
			if (Utils.random.nextInt(10) < 1) {
				// large random change
				randomHomeY();
			} else {
				if (_homeY >= 0) {
					if (Utils.random.nextBoolean()) {
	                	// increase
						increaseHomeY();
					} else {
						// decrease
						decreaseHomeY();
					}
				}
			}
		}
		// check if organism is inside allowed homeY % coordinates
		if (_homeY != -1) {
			if (_homeY > 100) {
				_homeY = 100;
			} else {
				if (_homeY < 0) {
					_homeY = 0;
				}
			}
		}
		_base1X = parentCode.getBase1X();
		if (Utils.coordinateMutation()) {
			// mutate base1X
			if (Utils.random.nextInt(10) < 1) {
				// large random change
				randomBase1X();
			} else {
				if (_base1X >= 0) {
					if (Utils.random.nextBoolean()) {
	                	// increase
						increaseBase1X();
					} else {
						// decrease
						decreaseBase1X();
					}
				}
			}
		}
		// check if organism is inside allowed base1X % coordinates
		if (_base1X != -1) {
			if (_base1X > 100) {
				_base1X = 100;
			} else {
				if (_base1X < 0) {
					_base1X = 0;
				}
			}
		}
		_base1Y = parentCode.getBase1Y();
		if (Utils.coordinateMutation()) {
			// mutate base1Y
			if (Utils.random.nextInt(10) < 1) {
				// large random change
				randomBase1Y();
			} else {
				if (_base1Y >= 0) {
					if (Utils.random.nextBoolean()) {
	                	// increase
						increaseBase1Y();
					} else {
						// decrease
						decreaseBase1Y();
					}
				}
			}
		}
		// check if organism is inside allowed base1Y % coordinates
		if (_base1Y != -1) {
			if (_base1Y > 100) {
				_base1Y = 100;
			} else {
				if (_base1Y < 0) {
					_base1Y = 0;
				}
			}
		}
		_base2X = parentCode.getBase2X();
		if (Utils.coordinateMutation()) {
			// mutate base2X
			if (Utils.random.nextInt(10) < 1) {
				// large random change
				randomBase2X();
			} else {
				if (_base2X >= 0) {
					if (Utils.random.nextBoolean()) {
	                	// increase
						increaseBase2X();
					} else {
						// decrease
						decreaseBase2X();
					}
				}
			}
		}
		// check if organism is inside allowed base2X % coordinates
		if (_base2X != -1) {
			if (_base2X > 100) {
				_base2X = 100;
			} else {
				if (_base2X < 0) {
					_base2X = 0;
				}
			}
		}
		_base2Y = parentCode.getBase2Y();
		if (Utils.coordinateMutation()) {
			// mutate base2Y
			if (Utils.random.nextInt(10) < 1) {
				// large random change
				randomBase2Y();
			} else {
				if (_base2Y >= 0) {
					if (Utils.random.nextBoolean()) {
	                	// increase
						increaseBase2Y();
					} else {
						// decrease
						decreaseBase2Y();
					}
				}
			}
		}
		// check if organism is inside allowed base2Y % coordinates
		if (_base2Y != -1) {
			if (_base2Y > 100) {
				_base2Y = 100;
			} else {
				if (_base2Y < 0) {
					_base2Y = 0;
				}
			}
		}
		if (Utils.random.nextInt(10000) < _mutationrate) {
			// change hox plan
			randomHox();
			// keep symmetry
			_symmetry = parentCode.getSymmetry();
			// keep mirror
			_mirror = parentCode.getMirror();
			// keep number of segments
			nGenes = parentCode.getNGenes();
			if (_hox != parentCode.getHox()) {
				_updateClade = -1;
			}
		} else {
			// keep hox plan
			_hox = parentCode.getHox();
			if (Utils.random.nextInt(10000) < _mutationrate) {
				// change symmetry
				randomSymmetry();
				// keep mirror
				_mirror = parentCode.getMirror();
				// keep number of segments
				nGenes = parentCode.getNGenes();
				if (_symmetry != parentCode.getSymmetry()) {
					_updateClade = -1;
				}
			} else {
				// keep symmetry
				_symmetry = parentCode.getSymmetry();
				if (Utils.random.nextInt(10000) < _mutationrate) {
					// change mirror
					randomMirror();
					// keep number of segments
					nGenes = parentCode.getNGenes();
					if (_mirror != parentCode.getMirror()) {
						_updateClade = -1;
					}
				} else {
					// keep mirror
					_mirror = parentCode.getMirror();
					if (Utils.random.nextInt(10000) < _mutationrate) {
						// change number of segments
						if (Utils.random.nextBoolean()) {
							// increase segments
							if (parentCode.getNGenes() >= 100) {
								nGenes = parentCode.getNGenes();
							} else {
								nGenes = parentCode.getNGenes() + 1;
								addedGene = Utils.random.nextInt(nGenes);
								_updateClade = -1;
							}
						} else {
						    // decrease segments
							if (parentCode.getNGenes() <= 1) {
								nGenes = parentCode.getNGenes();
							} else {
								nGenes = parentCode.getNGenes() - 1;
								removedGene = Utils.random.nextInt(parentCode.getNGenes());
								_updateClade = -1;
								repairBranch = true;
							}
						}
					} else {
					    // keep number of segments
						nGenes = parentCode.getNGenes();
					}
				}
			}
		}
		// Create genes
		_genes = new Gene[nGenes];
		for (i=0,j=0; i<nGenes; i++,j++) {
			if (removedGene == j) {
				i--;
				continue;
			}
			if (addedGene == i) {
				if (Utils.random.nextInt(100) < _clonerate) {
					// Clone the gene after or before itself, and always randomize rotation
					if (i == 0) {
						clonedGene = -1;
					} else {
						if (i<nGenes-1) {
							if (Utils.random.nextBoolean()) {
								clonedGene = -1;
							} else {
								clonedGene = 1;
								j--;
							}
						} else {
							clonedGene = 1;
							j--;
						}
					}
				} else {
					// Create a new gene
					_genes[i] = new Gene();
					_genes[i].randomize();
					if (Utils.random.nextBoolean()) {
						_genes[i].setBranch(-1);
					} else {
						_genes[i].setBranch(Utils.random.nextInt(i+1));
					}
					if (Utils.random.nextBoolean()) {
						if (Utils.random.nextBoolean()) {
							if (Utils.random.nextBoolean()) {
								_genes[i].setStack(1);
							} else {
								_genes[i].setStack(2);
							}
						} else {
							if (Utils.random.nextBoolean()) {
								_genes[i].setStack(-1);
							} else {
								_genes[i].setStack(-2);
							}
						}
					} else {
						_genes[i].setStack(0);
					}
					if (Utils.random.nextBoolean()) {
						_genes[i].setFold(Utils.random.nextInt(6)+1);
					} else {
						_genes[i].setFold(0);
					}
					_genes[i].setChiral((Utils.random.nextInt(4)*2)-3);
					if (Utils.random.nextBoolean()) {
						if (Utils.random.nextBoolean()) {
							if (Utils.random.nextBoolean()) {
								if (Utils.random.nextBoolean()) {
									_genes[i].setRadial(0);
								} else {
									_genes[i].setRadial(90);
								}
							} else {
								if (Utils.random.nextBoolean()) {
									_genes[i].setRadial(120);
								} else {
									_genes[i].setRadial(135);
								}
							}
						} else {
							if (Utils.random.nextBoolean()) {
								if (Utils.random.nextBoolean()) {
									_genes[i].setRadial(180);
								} else {
									_genes[i].setRadial(240);
								}
							} else {
								if (Utils.random.nextBoolean()) {
									_genes[i].setRadial(270);
								} else {
									_genes[i].setRadial(360);
								}
							}
						}
					} else {
						_genes[i].setRadial(Utils.random.nextInt(361));
					}
					j--;
					continue;
				}
			}
			randomLength = randomTheta = randomBranch = randomStack = randomFold = randomChiral = randomRadial = randomredReaction = randomgreenReaction = randomblueReaction
			= randomplagueReaction = randomscourgeReaction = randomwhiteReaction = randomgrayReaction = randomsilverReaction = randomdefaultReaction = randomconsumerReaction
			= randomplantReaction = randommagentaReaction = randomroseReaction = randompinkReaction = randomcoralReaction = randomorangeReaction = randombarkReaction
			= randomivyReaction = randomvioletReaction = randomvirusReaction = randommaroonReaction = randomcrimsonReaction = randomoliveReaction = randommintReaction
			= randomlavenderReaction = randomcreamReaction = randomspikeReaction = randomfallowReaction = randomlightblueReaction = randomochreReaction = randomskyReaction
			= randomlilacReaction = randomfireReaction = randomlightbrownReaction = randomgreenbrownReaction = randombrownReaction = randomiceReaction = randombrokenReaction
			= randomsickReaction = randomfriendReaction = randomColor = false;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomLength = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomTheta = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomBranch = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomStack = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomFold = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomChiral = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomRadial = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomredReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomgreenReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomblueReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomplagueReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomscourgeReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomwhiteReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomgrayReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomsilverReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomdefaultReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomconsumerReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomplantReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randommagentaReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomroseReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randompinkReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomcoralReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomorangeReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randombarkReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomivyReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomvioletReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomvirusReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randommaroonReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomcrimsonReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomoliveReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randommintReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomlavenderReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomcreamReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomspikeReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomfallowReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomlightblueReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomochreReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomskyReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomlilacReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomfireReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomlightbrownReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomgreenbrownReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randombrownReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomiceReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randombrokenReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomsickReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomfriendReaction = true;
			if (Utils.random.nextInt(10000) < _mutationrate)
				randomColor = true;
			if (randomLength || randomTheta || randomBranch || repairBranch || randomStack || randomFold || randomChiral || randomRadial || randomredReaction
				|| randomgreenReaction || randomblueReaction || randomplagueReaction || randomscourgeReaction || randomwhiteReaction || randomgrayReaction
				|| randomsilverReaction || randomdefaultReaction || randomconsumerReaction || randomplantReaction || randommagentaReaction || randomroseReaction
				|| randompinkReaction || randomcoralReaction || randomorangeReaction || randombarkReaction || randomivyReaction || randomvioletReaction
				|| randomvirusReaction || randommaroonReaction || randomcrimsonReaction || randomoliveReaction || randommintReaction || randomlavenderReaction
				|| randomcreamReaction || randomspikeReaction || randomfallowReaction || randomlightblueReaction || randomochreReaction || randomskyReaction
				|| randomlilacReaction || randomfireReaction || randomlightbrownReaction || randomgreenbrownReaction || randombrownReaction || randomiceReaction
				|| randombrokenReaction || randomsickReaction || randomfriendReaction || randomColor || clonedGene != 0) {
				_genes[i] = new Gene();
				if (clonedGene != 0) {
					if ((Utils.random.nextBoolean()) || (randomLength)) {
						_genes[i].randomizeLength();
					} else {
						_genes[i].setLength(parentCode.getGene(j).getLength());
					}
					_genes[i].randomizeTheta();
					if (Utils.random.nextBoolean()) {
						if (Utils.random.nextBoolean()) {
							if (Utils.random.nextBoolean()) {
								if (Utils.random.nextBoolean()) {
									_genes[i].setRadial(0);
								} else {
									_genes[i].setRadial(90);
								}
							} else {
								if (Utils.random.nextBoolean()) {
									_genes[i].setRadial(120);
								} else {
									_genes[i].setRadial(135);
								}
							}
						} else {
							if (Utils.random.nextBoolean()) {
								if (Utils.random.nextBoolean()) {
									_genes[i].setRadial(180);
								} else {
									_genes[i].setRadial(240);
								}
							} else {
								if (Utils.random.nextBoolean()) {
									_genes[i].setRadial(270);
								} else {
									_genes[i].setRadial(360);
								}
							}
						}
					} else {
						_genes[i].setRadial(Utils.random.nextInt(361));
					}
					if ((Utils.random.nextInt(4) < 1) || (randomBranch)) {
						if (Utils.random.nextBoolean()) {
							_genes[i].setBranch(-1);
						} else {
							_genes[i].setBranch(Utils.random.nextInt(i+1));
						}
					} else {
						_genes[i].setBranch(parentCode.getGene(j).getBranch());
						if (clonedGene == 1) {
							if (_genes[i].getBranch() == -1) {
								if (Utils.random.nextBoolean()) {
									_genes[i].setBranch(i-1);
								} else {
									if (Utils.random.nextBoolean()) {
										_genes[i].setBranch(i);
									}
								}
							} else {
								if (Utils.random.nextBoolean()) {
									if (Utils.random.nextBoolean()) {
										_genes[i].setBranch(-1);
									} else {
										_genes[i].setBranch(i);
									}
								}
							}
						}
					}
				} else {
					if (randomLength)
						_genes[i].randomizeLength();
					else
						_genes[i].setLength(parentCode.getGene(j).getLength());
					if (randomTheta)
						_genes[i].randomizeTheta();
					else
						_genes[i].setTheta(parentCode.getGene(j).getTheta());
					if (randomRadial) {
						if (Utils.random.nextBoolean()) {
							if (Utils.random.nextBoolean()) {
								if (Utils.random.nextBoolean()) {
									if (Utils.random.nextBoolean()) {
										_genes[i].setRadial(0);
									} else {
										_genes[i].setRadial(90);
									}
								} else {
									if (Utils.random.nextBoolean()) {
										_genes[i].setRadial(120);
									} else {
										_genes[i].setRadial(135);
									}
								}
							} else {
								if (Utils.random.nextBoolean()) {
									if (Utils.random.nextBoolean()) {
										_genes[i].setRadial(180);
									} else {
										_genes[i].setRadial(240);
									}
								} else {
									if (Utils.random.nextBoolean()) {
										_genes[i].setRadial(270);
									} else {
										_genes[i].setRadial(360);
									}
								}
							}
						} else {
							_genes[i].setRadial(Utils.random.nextInt(361));
						}
					} else {
						_genes[i].setRadial(parentCode.getGene(j).getRadial());
					}
					if (randomBranch) {
						if (Utils.random.nextBoolean()) {
							_genes[i].setBranch(-1);
						} else {
							_genes[i].setBranch(Utils.random.nextInt(i+1));
						}
					} else {
						_genes[i].setBranch(parentCode.getGene(j).getBranch());
						if ((repairBranch) && (_genes[i].getBranch() > i)) {
							_genes[i].setBranch(i);
						}
					}
				}
				if (randomStack) {
					if (Utils.random.nextBoolean()) {
						if (Utils.random.nextBoolean()) {
							if (Utils.random.nextBoolean()) {
								_genes[i].setStack(1);
							} else {
								_genes[i].setStack(2);
							}
						} else {
							if (Utils.random.nextBoolean()) {
								_genes[i].setStack(-1);
							} else {
								_genes[i].setStack(-2);
							}
						}
					} else {
						_genes[i].setStack(0);
					}
				} else {
					_genes[i].setStack(parentCode.getGene(j).getStack());
				}
				if (randomChiral) {
					_genes[i].setChiral((Utils.random.nextInt(4)*2)-3);
				} else {
					_genes[i].setChiral(parentCode.getGene(j).getChiral());
				}
				if (randomFold) {
					if (Utils.random.nextBoolean()) {
						_genes[i].setFold(Utils.random.nextInt(6)+1);
					} else {
						_genes[i].setFold(0);
					}
				} else {
					_genes[i].setFold(parentCode.getGene(j).getFold());
				}
				if (randomredReaction)
					_genes[i].randomizeredReaction();
				else
					_genes[i].setredReaction(parentCode.getGene(j).getredReaction());
				if (randomgreenReaction)
					_genes[i].randomizegreenReaction();
				else
					_genes[i].setgreenReaction(parentCode.getGene(j).getgreenReaction());
				if (randomblueReaction)
					_genes[i].randomizeblueReaction();
				else
					_genes[i].setblueReaction(parentCode.getGene(j).getblueReaction());
				if (randomplagueReaction)
					_genes[i].randomizeplagueReaction();
				else
					_genes[i].setplagueReaction(parentCode.getGene(j).getplagueReaction());
				if (randomscourgeReaction)
					_genes[i].randomizescourgeReaction();
				else
					_genes[i].setscourgeReaction(parentCode.getGene(j).getscourgeReaction());
				if (randomwhiteReaction)
					_genes[i].randomizewhiteReaction();
				else
					_genes[i].setwhiteReaction(parentCode.getGene(j).getwhiteReaction());
				if (randomgrayReaction)
					_genes[i].randomizegrayReaction();
				else
					_genes[i].setgrayReaction(parentCode.getGene(j).getgrayReaction());
				if (randomsilverReaction)
					_genes[i].randomizesilverReaction();
				else
					_genes[i].setsilverReaction(parentCode.getGene(j).getsilverReaction());
				if (randomdefaultReaction)
					_genes[i].randomizedefaultReaction();
				else
					_genes[i].setdefaultReaction(parentCode.getGene(j).getdefaultReaction());
				if (randomconsumerReaction)
					_genes[i].randomizeconsumerReaction();
				else
					_genes[i].setconsumerReaction(parentCode.getGene(j).getconsumerReaction());
				if (randomplantReaction)
					_genes[i].randomizeplantReaction();
				else
					_genes[i].setplantReaction(parentCode.getGene(j).getplantReaction());
				if (randommagentaReaction)
					_genes[i].randomizemagentaReaction();
				else
					_genes[i].setmagentaReaction(parentCode.getGene(j).getmagentaReaction());
				if (randomroseReaction)
					_genes[i].randomizeroseReaction();
				else
					_genes[i].setroseReaction(parentCode.getGene(j).getroseReaction());
				if (randompinkReaction)
					_genes[i].randomizepinkReaction();
				else
					_genes[i].setpinkReaction(parentCode.getGene(j).getpinkReaction());
				if (randomcoralReaction)
					_genes[i].randomizecoralReaction();
				else
					_genes[i].setcoralReaction(parentCode.getGene(j).getcoralReaction());
				if (randomorangeReaction)
					_genes[i].randomizeorangeReaction();
				else
					_genes[i].setorangeReaction(parentCode.getGene(j).getorangeReaction());
				if (randombarkReaction)
					_genes[i].randomizebarkReaction();
				else
					_genes[i].setbarkReaction(parentCode.getGene(j).getbarkReaction());
				if (randomivyReaction)
					_genes[i].randomizeivyReaction();
				else
					_genes[i].setivyReaction(parentCode.getGene(j).getivyReaction());
				if (randomvioletReaction)
					_genes[i].randomizevioletReaction();
				else
					_genes[i].setvioletReaction(parentCode.getGene(j).getvioletReaction());
				if (randomvirusReaction)
					_genes[i].randomizevirusReaction();
				else
					_genes[i].setvirusReaction(parentCode.getGene(j).getvirusReaction());
				if (randommaroonReaction)
					_genes[i].randomizemaroonReaction();
				else
					_genes[i].setmaroonReaction(parentCode.getGene(j).getmaroonReaction());
				if (randomcrimsonReaction)
					_genes[i].randomizecrimsonReaction();
				else
					_genes[i].setcrimsonReaction(parentCode.getGene(j).getcrimsonReaction());
				if (randomoliveReaction)
					_genes[i].randomizeoliveReaction();
				else
					_genes[i].setoliveReaction(parentCode.getGene(j).getoliveReaction());
				if (randommintReaction)
					_genes[i].randomizemintReaction();
				else
					_genes[i].setmintReaction(parentCode.getGene(j).getmintReaction());
				if (randomlavenderReaction)
					_genes[i].randomizelavenderReaction();
				else
					_genes[i].setlavenderReaction(parentCode.getGene(j).getlavenderReaction());
				if (randomcreamReaction)
					_genes[i].randomizecreamReaction();
				else
					_genes[i].setcreamReaction(parentCode.getGene(j).getcreamReaction());
				if (randomspikeReaction)
					_genes[i].randomizespikeReaction();
				else
					_genes[i].setspikeReaction(parentCode.getGene(j).getspikeReaction());
				if (randomfallowReaction)
					_genes[i].randomizefallowReaction();
				else
					_genes[i].setfallowReaction(parentCode.getGene(j).getfallowReaction());
				if (randomlightblueReaction)
					_genes[i].randomizelightblueReaction();
				else
					_genes[i].setlightblueReaction(parentCode.getGene(j).getlightblueReaction());
				if (randomochreReaction)
					_genes[i].randomizeochreReaction();
				else
					_genes[i].setochreReaction(parentCode.getGene(j).getochreReaction());
				if (randomskyReaction)
					_genes[i].randomizeskyReaction();
				else
					_genes[i].setskyReaction(parentCode.getGene(j).getskyReaction());
				if (randomlilacReaction)
					_genes[i].randomizelilacReaction();
				else
					_genes[i].setlilacReaction(parentCode.getGene(j).getlilacReaction());
				if (randomfireReaction)
					_genes[i].randomizefireReaction();
				else
					_genes[i].setfireReaction(parentCode.getGene(j).getfireReaction());
				if (randomlightbrownReaction)
					_genes[i].randomizelightbrownReaction();
				else
					_genes[i].setlightbrownReaction(parentCode.getGene(j).getlightbrownReaction());
				if (randomgreenbrownReaction)
					_genes[i].randomizegreenbrownReaction();
				else
					_genes[i].setgreenbrownReaction(parentCode.getGene(j).getgreenbrownReaction());
				if (randombrownReaction)
					_genes[i].randomizebrownReaction();
				else
					_genes[i].setbrownReaction(parentCode.getGene(j).getbrownReaction());
				if (randomiceReaction)
					_genes[i].randomizeiceReaction();
				else
					_genes[i].seticeReaction(parentCode.getGene(j).geticeReaction());
				if (randombrokenReaction)
					_genes[i].randomizebrokenReaction();
				else
					_genes[i].setbrokenReaction(parentCode.getGene(j).getbrokenReaction());
				if (randomsickReaction)
					_genes[i].randomizesickReaction();
				else
					_genes[i].setsickReaction(parentCode.getGene(j).getsickReaction());
				if (randomfriendReaction)
					_genes[i].randomizefriendReaction();
				else
					_genes[i].setfriendReaction(parentCode.getGene(j).getfriendReaction());
				if (randomColor) {
					_genes[i].randomizeColor();
					if ((!getGene(i).getColor().equals(parentCode.getGene(j).getColor())) && (clonedGene == 0)) {
						if (_updateClade <= 0) {
							_updateClade = 1;
						} else {
							_updateClade++;
						}
					}
				} else {
					_genes[i].setColor(parentCode.getGene(j).getColor());
				}
				if (clonedGene != 0) {
					if (clonedGene == -1) {
						j--;
					}
					clonedGene = 0;
				}
			} else {
				_genes[i] = parentCode.getGene(j);
			}			
		}
        
		if (Utils.random.nextInt(10000) < _mutationrate)
			randomActivity();
		else
			_activity = parentCode.getActivity();
		if (Utils.random.nextInt(10000) < _mutationrate)
			randomModifiesmaroon();
		else
			_modifiesmaroon = parentCode.getModifiesmaroon();
		if (Utils.random.nextInt(10000) < _mutationrate)
			randomModifiescream();
		else
			_modifiescream = parentCode.getModifiescream();
		if (Utils.random.nextInt(10000) < _mutationrate)
			randomModifiescrimson();
		else
			_modifiescrimson = parentCode.getModifiescrimson();
		if (Utils.random.nextInt(10000) < _mutationrate)
			randomModifiesfallow();
		else
			_modifiesfallow = parentCode.getModifiesfallow();
		if (Utils.random.nextInt(10000) < _mutationrate)
			randomModifiesspore();
		else
			_modifiesspore = parentCode.getModifiesspore();
		if (Utils.random.nextInt(10000) < _mutationrate)
			randomAdaptspore();
		else
			_adaptspore = parentCode.getAdaptspore();
		if (Utils.random.nextInt(10000) < _mutationrate)
			randomModifiesblack();
		else
			_modifiesblack = parentCode.getModifiesblack();
		if (Utils.random.nextInt(10000) < _mutationrate)
			randomAdaptblack();
		else
			_adaptblack = parentCode.getAdaptblack();
		if (Utils.random.nextInt(10000) < _mutationrate)
			randomPlague();
		else
			_plague = parentCode.getPlague();
		if (Utils.random.nextInt(10000) < _mutationrate)
			randomDisperseChildren();
		else
			_disperseChildren = parentCode.getDisperseChildren();
		if (Utils.random.nextInt(10000) < _mutationrate)
			randomGenerationBattle();
		else
			_generationBattle = parentCode.getGenerationBattle();
		if (Utils.random.nextInt(10000) < _mutationrate)
			randomSiblingBattle();
		else
			_siblingBattle = parentCode.getSiblingBattle();
		if (Utils.random.nextInt(10000) < _mutationrate)
			randomAltruist();
		else
			_altruist = parentCode.getAltruist();
		if (Utils.random.nextInt(10000) < _mutationrate)
			randomFamilial();
		else
			_familial = parentCode.getFamilial();
		if (Utils.random.nextInt(10000) < _mutationrate)
			randomSocial();
		else
			_social = parentCode.getSocial();
		if (Utils.random.nextInt(10000) < _mutationrate)
			randomPeaceful();
		else
			_peaceful = parentCode.getPeaceful();
		if (Utils.random.nextInt(10000) < _mutationrate)
			randomPassive();
		else
			_passive = parentCode.getPassive();
		if (Utils.random.nextInt(10000) < _mutationrate)
			randomClockwise();
		else
			_clockwise = parentCode.getClockwise();
		if (Utils.random.nextInt(10000) < _mutationrate)
			randomModifiesdrift();
		else
			_modifiesdrift = parentCode.getModifiesdrift();
		if (Utils.random.nextInt(10000) < _mutationrate)
			randomModifiespink();
		else
			_modifiespink = parentCode.getModifiespink();
		if (Utils.random.nextInt(10000) < _mutationrate)
			randomModifieslilac();
		else
			_modifieslilac = parentCode.getModifieslilac();
		if (Utils.random.nextInt(10000) < _mutationrate)
			randomModifiessky();
		else
			_modifiessky = parentCode.getModifiessky();
		if (Utils.random.nextInt(10000) < _mutationrate)
			randomModifiesleaf();
		else
			_modifiesleaf = parentCode.getModifiesleaf();
		if (Utils.random.nextInt(10000) < _mutationrate)
			randomHox4boost();
		else
			_hox4boost = parentCode.getHox4boost();
		if (Utils.random.nextInt(10000) < _mutationrate)
			randomSelfish();
		else
			_selfish = parentCode.getSelfish();
		// Add 1 to the generation number
		_generation = parentCode.getGeneration() + 1;
		// Add the clade identification
		_cladeID = parentCode.getcladeID();
	}

	/* (non-Javadoc)
	 * @see java.lang.Object#clone()
	 */
	@Override
	public Object clone() {
		GeneticCode newCode = null;
		try {
			newCode = (GeneticCode) super.clone();
			newCode._genes = new Gene[_genes.length];
			for (int i=0; i<_genes.length; i++)
				newCode._genes[i] = (Gene) _genes[i].clone();
		} catch (CloneNotSupportedException e) {// We should never reach this
		}
		return newCode;
	}
	
	/**
	 * Draws a representation of this genetic code. This representation
	 * is equivalent to draw an adult organism with this genetic code and
	 * no rotation.
	 * 
	 * @param g  The place where the representation is drawn.
	 * @param width  The width of the available space. 
	 * @param height  The height of the available space.
	 */
	public void draw(Graphics g, int width, int height) {
		int[][] x0 = new int[_symmetry][_genes.length];
		int[][] y0 = new int[_symmetry][_genes.length];
		int[][] x1 = new int[_symmetry][_genes.length];
		int[][] y1 = new int[_symmetry][_genes.length];
		int maxX = 0;
		int minX = 0;
		int maxY = 0;
		int minY = 0;
		double scale = 1.0;
		Vector2D v = new Vector2D();
		Graphics2D g2 = (Graphics2D) g;
		
		if (_hox > 1) {
			for (int i=0; i<_symmetry; i++) {
				for (int j=0; j<_genes.length; j++) {
					v.setModulus(_genes[j].getLength());
					if ((j==0) || (_genes[j].getBranch() == 0)) {
						if (_hox == 2) {
							if (_mirror == 1) {
								x0[i][j]=y0[i][j]=0;
								if (i%2==0) {
									v.setTheta(_genes[j].getTheta()+i*((double)_genes[j].getRadial()/45)*Math.PI/_symmetry);
								} else {
									v.setTheta(_genes[j].getTheta()+(i-1)*((double)_genes[j].getRadial()/45)*Math.PI/_symmetry);
									v.invertX();
								}	
							} else {
								if (_genes[j].getStack() != 0) {
									x0[i][j]=y0[i][j]=0;
									if ((_genes[j].getRadial() < 90) && (j>0)) {
										v.setTheta(_genes[j].getTheta());
									} else {
										if ((_genes[j].getRadial() < 180) || (j==0)) {
											if ((_genes[j].getChiral() < 0) || i%2==0) {
												v.setTheta(_genes[j].getTheta()+i*2*Math.PI/_symmetry);
											} else {
												v.setTheta(_genes[j].getTheta()+(i-1)*2*Math.PI/_symmetry);
												v.invertX();
											}
										} else {
											if (_genes[j].getRadial() < 270) {
												if ((_genes[j].getChiral() < 0) || i%2==0) {
													v.setTheta(_genes[j].getTheta()+i*4*Math.PI/_symmetry);
												} else {
													v.setTheta(_genes[j].getTheta()+(i-1)*4*Math.PI/_symmetry);
													v.invertX();
												}
											} else {
												if (_symmetry == 8) {
													if ((_genes[j].getChiral() < 0) || i%2==0) {
														v.setTheta(_genes[j].getTheta()+i*8*Math.PI/_symmetry);
													} else {
														v.setTheta(_genes[j].getTheta()+(i-1)*8*Math.PI/_symmetry);
														v.invertX();
													}
												} else {
													if ((_genes[j].getChiral() < 0) || i%2==0) {
														v.setTheta(_genes[j].getTheta()+i*6*Math.PI/_symmetry);
													} else {
														v.setTheta(_genes[j].getTheta()+(i-1)*6*Math.PI/_symmetry);
														v.invertX();
													}
												}
											}
										}
									}
								} else {
									x0[i][j]=y0[i][j]=0;
									if ((_genes[j].getChiral() < 0) || i%2==0) {
										v.setTheta(_genes[j].getTheta()+i*((double)_genes[j].getRadial()/45)*Math.PI/_symmetry);
									} else {
										v.setTheta(_genes[j].getTheta()+(i-1)*((double)_genes[j].getRadial()/45)*Math.PI/_symmetry);
										v.invertX();
									}
								}
							}
						} else {
							if (_hox == 3) {
								if (_mirror == 0) {
									if (j==0) {
										if (i<=0) {
											x0[i][j]=y0[i][j]=0;
											v.setTheta((_genes[j].getTheta()));
										} else {
											x0[i][j] = x1[i-1][0];
											y0[i][j] = y1[i-1][0];
											v.setTheta(_genes[j].getTheta()+i*2*Math.PI/_symmetry);
										}
									} else {
										if (i<=0) {
											x0[i][j]=y0[i][j]=0;
											v.setTheta((_genes[j].getTheta()));
										} else {
											if (_genes[j].getStack() == 0) {
												x0[i][j] = x1[i-1][0];
												y0[i][j] = y1[i-1][0];
												if (_symmetry%2 != 0 || i%2==0) {
													v.setTheta(_genes[j].getTheta()+i*2*Math.PI/_symmetry);
												} else {
													v.setTheta(((double)_genes[j].getRadial()/57.5)+i*2*Math.PI/_symmetry);
												}									
											} else {
												if ((_genes[j].getStack() == -2) || (_symmetry%2 != 0)) {
													x0[i][j]=y0[i][j]=0;												
													if (i%2==0) {
														v.setTheta((_genes[j].getTheta()));
													} else {
														if (_genes[j].getFold() <= 0) {
															v.setTheta(((double)_genes[j].getRadial()/57.5));
														} else {
															v.setTheta(_genes[j].getTheta()+((double)1/12)*Math.PI/_symmetry);
														}
													}
												} else {
													if ((_genes[j].getStack() > 0) || (_symmetry <= 4)) {
														if (i<=1) {
															x0[i][j]=y0[i][j]=0;
															if (i%2==0) {
																v.setTheta((_genes[j].getTheta()));
															} else {
																if (_genes[j].getFold() <= 0) {
																	v.setTheta(((double)_genes[j].getRadial()/57.5)+i*2*Math.PI/_symmetry);
																} else {
																	v.setTheta(_genes[j].getTheta()+((double)1/12)+(i-1)*2*Math.PI/_symmetry);
																}
															}
														} else {
															if (i%2==0) {
																x0[i][j] = x1[i-1][0];
																y0[i][j] = y1[i-1][0];
																v.setTheta(_genes[j].getTheta()+i*2*Math.PI/_symmetry);
															} else {
																x0[i][j] = x1[i-2][0];
																y0[i][j] = y1[i-2][0];
																if (_genes[j].getFold() <= 0) {
																	v.setTheta(((double)_genes[j].getRadial()/57.5)+i*2*Math.PI/_symmetry);
																} else {
																	v.setTheta(_genes[j].getTheta()+((double)1/12)+(i-1)*2*Math.PI/_symmetry);
																}
															}
														}
													} else {
														if (((i<=2) && (_symmetry == 6)) || (i<=3)) {
															x0[i][j]=y0[i][j]=0;
															if (i%2==0) {
																v.setTheta((_genes[j].getTheta()));
															} else {
																if (_genes[j].getFold() <= 0) {
																	v.setTheta(((double)_genes[j].getRadial()/57.5));
																} else {
																	v.setTheta(_genes[j].getTheta()+((double)1/12)*Math.PI/_symmetry);
																}
															}
														} else {
															if (_symmetry == 6) {
																x0[i][j] = x1[2][0];
																y0[i][j] = y1[2][0];
															} else {
																x0[i][j] = x1[3][0];
																y0[i][j] = y1[3][0];
															}
															if (i%2==0) {
																v.setTheta((_genes[j].getTheta()));
																v.invertX();
																v.invertY();
															} else {
																if (_genes[j].getFold() <= 0) {
																	v.setTheta(((double)_genes[j].getRadial()/57.5));
																	v.invertX();
																	v.invertY();
																} else {
																	v.setTheta(_genes[j].getTheta()+((double)1/12)*Math.PI/_symmetry);
																	v.invertX();
																	v.invertY();
																}
															}
														}
													}
												}
											}
										}
									}
								} else {
									if ((_genes[j].getStack() == 0) && (j>=1)) {
										if ((_genes[0].getChiral() > 0) && (_symmetry%2==0)) {
											if (_genes[j].getChiral() < 0) {
												if (i<(_symmetry - (2 * Math.round((double)_genes[j].getFold()/2)))) {
													if (i<=1) {
														if (i%2==0) {
															x0[i][j]=y0[i][j]=0;
														} else {
															x0[i][j]=1;
															y0[i][j]=0;
														}	
													} else {
														x0[i][j] = x1[i-2][0];
														y0[i][j] = y1[i-2][0];
													}
												} else {
													if (i%2==0) {
														x0[i][j]=y0[i][j]=0;
													} else {
														x0[i][j]=1;
														y0[i][j]=0;
													}
												}
											} else {
												if (i<(_symmetry - (2 * Math.round((double)_genes[j].getFold()/2)))) {
													x0[i][j] = x1[i][0];
													y0[i][j] = y1[i][0];
												} else {
													if ((_genes[0].getStack() == 0) && (_genes[0].getChiral() == 3)) {
														if (i%2==0) {
															x0[i][j]=y0[i][j]=0;
														} else {
															x0[i][j]=1;
															y0[i][j]=0;
														}
													} else {
														if (i<=1) {
															x0[i][j] = x1[i][0];
															y0[i][j] = y1[i][0];
													    } else if (i<=3) {
															x0[i][j] = x1[i-2][0];
															y0[i][j] = y1[i-2][0];
														} else if (i<=5) {
															x0[i][j] = x1[i-4][0];
															y0[i][j] = y1[i-4][0];
														} else {
															x0[i][j] = x1[i-6][0];
															y0[i][j] = y1[i-6][0];
														}
													}
												}
											}
										} else {
											if (i==0) {
												if (_genes[j].getChiral() < 0) {
													x0[i][j]=y0[i][j]=0;
												} else {
													x0[i][j] = x1[i][0];
													y0[i][j] = y1[i][0];
												}
											} else {
												if (_genes[j].getChiral() < 0) {
													if (i<(_symmetry - _genes[j].getFold())) {
														if ((i%2==0) || (_genes[j].getChiral() == -3)) {
															x0[i][j] = x1[i-1][0];
															y0[i][j] = y1[i-1][0];
														} else {
															if (i==1) {
																x0[i][j]=y0[i][j]=0;
															} else {
																x0[i][j] = x1[i-2][0];
																y0[i][j] = y1[i-2][0];
															}
														}
													} else {					
														x0[i][j]=y0[i][j]=0;
													}
												} else {
													if (i<(_symmetry - _genes[j].getFold())) {
														if ((i%2==0) || (_genes[j].getChiral() == 3)) {
															x0[i][j] = x1[i][0];
															y0[i][j] = y1[i][0];
														} else {
															x0[i][j] = x1[i-1][0];
															y0[i][j] = y1[i-1][0];
														}
													} else {
														x0[i][j] = x1[0][0];
														y0[i][j] = y1[0][0];
													}
												}
											}
										}
										if (i%2==0)
											v.setTheta(_genes[j].getTheta());
										else {
											v.setTheta(_genes[j].getTheta());
											v.invertX();
										}
									} else {
										if ((_genes[0].getChiral() > 0) && (_symmetry%2==0)) {
											if (i<=1) {
												if (j==0) {
													if (i%2==0) {
														x0[i][j]=y0[i][j]=0;
													} else {
														x0[i][j]=1;
														y0[i][j]=0;
													}
												} else {
													if (_genes[j].getStack() < 0) {
														if (i%2==0) {
															x0[i][j]=y0[i][j]=0;
														} else {
															x0[i][j]=1;
															y0[i][j]=0;
														}
													} else {
														if ((_genes[0].getStack() == 0) && (_genes[0].getChiral() == 3)) {
															if (i%2==0) {
																x0[i][j]=y0[i][j]=0;
															} else {
																x0[i][j]=1;
																y0[i][j]=0;
															}
														} else {
															x0[i][j] = x1[i][0];
															y0[i][j] = y1[i][0];
														}
													}
												}
												if (_genes[j].getStack() == 0) {
													v.setTheta(0.5*Math.PI);
												} else {
													v.setTheta((Math.abs(_genes[j].getStack())-0.5)*Math.PI);
												}
											} else {
												if (_genes[j].getStack() == 0) {
													if ((_genes[j].getChiral() == 1) && (_symmetry >= 6)) {
														if ((_genes[j].getFold() <= 0) || (i<_symmetry-2)) {
															if ((i==4) || (i==5)) {
																if (i%2==0) {
																	x0[i][j]=y0[i][j]=0;
																} else {
																	x0[i][j]=1;
																	y0[i][j]=0;
																}
															} else {
																x0[i][j] = x1[i-2][0];
																y0[i][j] = y1[i-2][0];
															}
														} else {
															x0[i][j] = x1[0][0];
															y0[i][j] = y1[0][0];
														}
														if ((i<=3)) {
															v.setTheta(0.5*Math.PI);
														} else {
															v.setTheta((Math.abs(_genes[j].getStack())-0.5)*Math.PI);
														}
													} else {
														if ((_genes[j].getFold() <= 0) || (i<_symmetry-2)) {
															if (i<=3) {
																if (i%2==0) {
																	x0[i][j]=y0[i][j]=0;
																} else {
																	x0[i][j]=1;
																	y0[i][j]=0;
																}
															} else {
																x0[i][j] = x1[i-2][0];
																y0[i][j] = y1[i-2][0];
															}
														} else {
															x0[i][j] = x1[0][0];
															y0[i][j] = y1[0][0];											
														}
														v.setTheta((Math.abs(_genes[j].getStack())-0.5)*Math.PI);
													}
												} else {
													if ((j==0) || (_genes[j].getStack() < 0)) {
														if (j==0) {														
															if ((_genes[j].getFold() <= 0) || (i<_symmetry-2)) {
																x0[i][j] = x1[i-2][0];
																y0[i][j] = y1[i-2][0];
															} else {
																if (i%2==0) {
																	x0[i][j]=y0[i][j]=0;
																} else {
																	x0[i][j]=1;
																	y0[i][j]=0;
																}
															}
														} else {					
															if (i<(_symmetry - (2 * Math.round((double)_genes[j].getFold()/2)))) {
																x0[i][j] = x1[i-2][0];
																y0[i][j] = y1[i-2][0];
															} else {
																if (i%2==0) {
																	x0[i][j]=y0[i][j]=0;
																} else {
																	x0[i][j]=1;
																	y0[i][j]=0;
																}
															}
														}
													} else {
														if (i<(_symmetry - (2 * Math.round((double)_genes[j].getFold()/2)))) {
															x0[i][j] = x1[i][0];
															y0[i][j] = y1[i][0];
														} else {
															if ((_genes[0].getStack() == 0) && (_genes[0].getChiral() == 3)) {
																if (i%2==0) {
																	x0[i][j]=y0[i][j]=0;
																} else {
																	x0[i][j]=1;
																	y0[i][j]=0;
																}
															} else {
																if (i<=3) {
																	x0[i][j] = x1[i-2][0];
																	y0[i][j] = y1[i-2][0];
																} else if (i<=5) {
																	x0[i][j] = x1[i-4][0];
																	y0[i][j] = y1[i-4][0];
																} else {
																	x0[i][j] = x1[i-6][0];
																	y0[i][j] = y1[i-6][0];
																}
															}
														}
													}
													v.setTheta((Math.abs(_genes[j].getStack())-0.5)*Math.PI);
												}
											}
										} else {
											if (i==0) {
												if ((j==0) || (_genes[j].getStack() < 0)) {
													x0[i][j]=y0[i][j]=0;
												} else {
													x0[i][j] = x1[i][0];
													y0[i][j] = y1[i][0];
												}
												v.setTheta((Math.abs(_genes[j].getStack())-0.5)*Math.PI);
											} else {
												if ((j==0) || (_genes[j].getStack() < 0)) {
													if (j==0) {
														if ((_genes[j].getFold() <= 0) || (i<(_symmetry-2)) || ((i<(_symmetry-1)) && (_genes[j].getFold() <= 3))) {
															x0[i][j] = x1[i-1][0];
															y0[i][j] = y1[i-1][0];
														} else {
															if (((_genes[j].getFold() <= 3) || (i<(_symmetry-1))) && (i>=2)) {
																x0[i][j] = x1[i-2][0];
																y0[i][j] = y1[i-2][0];
															} else {
																x0[i][j]=y0[i][j]=0;
															}									
														}
													} else {					
														if (i<(_symmetry - _genes[j].getFold())) {
															if ((i%2==0) || (_genes[j].getChiral() == -3) || (_genes[j].getChiral() == 3)) {
																x0[i][j] = x1[i-1][0];
																y0[i][j] = y1[i-1][0];
															} else {
																if (i==1) {
																	x0[i][j]=y0[i][j]=0;
																} else {
																	x0[i][j] = x1[i-2][0];
																	y0[i][j] = y1[i-2][0];
																}
															}
														} else {					
															x0[i][j]=y0[i][j]=0;
														}
													}
												} else {
													if (i<(_symmetry - _genes[j].getFold())) {
														if ((i%2==0) || (_genes[j].getChiral() == -3) || (_genes[j].getChiral() == 3)) {
															x0[i][j] = x1[i][0];
															y0[i][j] = y1[i][0];
														} else {
															x0[i][j] = x1[i-1][0];
															y0[i][j] = y1[i-1][0];
														}
													} else {
														x0[i][j] = x1[0][0];
														y0[i][j] = y1[0][0];
													}
												}
												v.setTheta((Math.abs(_genes[j].getStack())-0.5)*Math.PI);
											}
										}
									}
								}
							} else {
								if ((_genes[j].getStack() == 0) && (j>=1)) {
									if ((_symmetry == 2) && (_genes[0].getStack() == 1)) {
										if (_genes[j].getChiral() > 0) {
											x0[i][j] = x1[0][0];
											y0[i][j] = y1[0][0];
										} else {
											x0[i][j]=y0[i][j]=0;
										}
										v.setTheta(_genes[j].getTheta());
									} else if (_genes[j].getFold() <= 0) {
										x0[i][j]=y0[i][j]=0;
										v.setTheta(_genes[j].getTheta());
									} else {
										if (_genes[j].getFold() <= 2) {
											x0[i][j]=y0[i][j]=0;
											if (_genes[j].getFold() == 1) {
												v.setTheta(_genes[0].getTheta());
											} else {
												if (_genes[0].getStack() == -2) {
													if (_genes[0].getChiral() > 0) {
														v.setTheta(_genes[0].getTheta()+((double)_genes[0].getRadial()/((360/_symmetry) + 1))*Math.PI/_symmetry);
													} else {
														v.setTheta(_genes[0].getTheta()-((double)_genes[0].getRadial()/((360/_symmetry) + 1))*Math.PI/_symmetry);
													}
												} else {
													v.setTheta(_genes[0].getTheta());
												}
												v.invertX();
												v.invertY();
											}
										} else {
											if (_genes[j].getFold() <= 4) {
												x0[i][j]=y0[i][j]=0;
												if (_genes[0].getStack() == -2) {
													if (_genes[0].getChiral() > 0) {
														v.setTheta(_genes[0].getTheta()+(0.5*(double)_genes[0].getRadial()/((360/_symmetry) + 1))*Math.PI/_symmetry);
													} else {
														v.setTheta(_genes[0].getTheta()-(0.5*(double)_genes[0].getRadial()/((360/_symmetry) + 1))*Math.PI/_symmetry);
													}
												} else {
													if (_genes[0].getStack() == 1) {
														if (_genes[0].getChiral() > 0) {
															if (_symmetry%2==0) {
																v.setTheta(_genes[0].getTheta()+(0.5*((_symmetry/2)-1)*(double)_genes[0].getRadial()/135)*Math.PI/_symmetry);
															} else {
																v.setTheta(_genes[0].getTheta()+(0.5*((_symmetry/2)-0.5)*(double)_genes[0].getRadial()/135)*Math.PI/_symmetry);
															}
														} else {
															if (_symmetry%2==0) {
																v.setTheta(_genes[0].getTheta()-(0.5*((_symmetry/2)-1)*(double)_genes[0].getRadial()/135)*Math.PI/_symmetry);
															} else {
																v.setTheta(_genes[0].getTheta()-(0.5*((_symmetry/2)-0.5)*(double)_genes[0].getRadial()/135)*Math.PI/_symmetry);
															}
														}
													} else {
														if (_genes[0].getStack() == 2) {
															if (_genes[0].getChiral() > 0) {
																if (_symmetry%2==0) {
																	v.setTheta(_genes[0].getTheta()+(0.5*((_symmetry/2)-1)*(double)_genes[0].getRadial()/225)*Math.PI/_symmetry);
																} else {
																	v.setTheta(_genes[0].getTheta()+(0.5*((_symmetry/2)-0.5)*(double)_genes[0].getRadial()/225)*Math.PI/_symmetry);
																}
															} else {
																if (_symmetry%2==0) {
																	v.setTheta(_genes[0].getTheta()-(0.5*((_symmetry/2)-1)*(double)_genes[0].getRadial()/225)*Math.PI/_symmetry);
																} else {
																	v.setTheta(_genes[0].getTheta()-(0.5*((_symmetry/2)-0.5)*(double)_genes[0].getRadial()/225)*Math.PI/_symmetry);
																}
															}
														} else {
															v.setTheta(_genes[0].getTheta());
														}
													}
												}
												if (_genes[j].getFold() == 3) {
													v.invertX();
													v.invertY();
												}
											} else {
												if (i%2==0) {
													x0[i][j]=y0[i][j]=0;
													if (_genes[0].getStack() == -2) {
														if (_genes[0].getChiral() > 0) {
															v.setTheta(_genes[0].getTheta()+((double)_genes[0].getRadial()/((360/_symmetry) + 1))*Math.PI/_symmetry);
														} else {
															v.setTheta(_genes[0].getTheta()-((double)_genes[0].getRadial()/((360/_symmetry) + 1))*Math.PI/_symmetry);
														}
													} else {
														v.setTheta(_genes[0].getTheta());
													}
												} else {
													x0[i][j] = x1[0][j];
													y0[i][j] = y1[0][j];
													v.setTheta(_genes[0].getTheta());
												}
												v.invertX();
												v.invertY();
											}
										}
									}
								} else {
									if (i==0) {
										x0[i][j]=y0[i][j]=0;
										v.setTheta(_genes[j].getTheta());
									} else {
										if ((j==0) || (i<(_symmetry - _genes[j].getFold())) || (i==1)) {
											x0[i][j] = x1[i-1][j];
											y0[i][j] = y1[i-1][j];
											if (_genes[j].getStack() == -2) {
												if (i%2==0) {
													v.setTheta(_genes[j].getTheta());
												} else {
													if (_genes[j].getChiral() > 0) {
														v.setTheta(_genes[j].getTheta()+((double)_genes[j].getRadial()/((360/_symmetry) + 1))*Math.PI/_symmetry);
													} else {
														v.setTheta(_genes[j].getTheta()-((double)_genes[j].getRadial()/((360/_symmetry) + 1))*Math.PI/_symmetry);
													}
												}
											} else {
												if (_genes[j].getStack() == 2) {
													if (_genes[j].getChiral() > 0) {
														v.setTheta(_genes[j].getTheta()+i*((double)_genes[j].getRadial()/225)*Math.PI/_symmetry);
													} else {
														v.setTheta(_genes[j].getTheta()-i*((double)_genes[j].getRadial()/225)*Math.PI/_symmetry);
													}
												} else {
													if (_genes[j].getStack() == 1) {
														if (_symmetry > 2) {
															if (_genes[j].getChiral() > 0) {
																if (i<(_symmetry/2)) {
																	v.setTheta(_genes[j].getTheta()+i*((double)_genes[j].getRadial()/135)*Math.PI/_symmetry);
																} else {
																	v.setTheta(_genes[j].getTheta()+(_symmetry-1-i)*((double)_genes[j].getRadial()/135)*Math.PI/_symmetry);
																}
															} else {
																if (i<(_symmetry/2)) {
																	v.setTheta(_genes[j].getTheta()-i*((double)_genes[j].getRadial()/135)*Math.PI/_symmetry);
																} else {
																	v.setTheta(_genes[j].getTheta()-(_symmetry-1-i)*((double)_genes[j].getRadial()/135)*Math.PI/_symmetry);
																}
															}
														} else {
															v.setTheta(_genes[j].getTheta());
															v.invertX();
															v.invertY();
														}
													} else {
														v.setTheta(_genes[j].getTheta());
													}
												}
											}
										} else {
											if (i%2==0) {
												x0[i][j]=y0[i][j]=0;
												v.setTheta(_genes[j].getTheta());
											} else {
												x0[i][j] = x1[0][j];
												y0[i][j] = y1[0][j];
												if (_genes[j].getStack() == -2) {
													if (_genes[j].getChiral() > 0) {
														v.setTheta(_genes[j].getTheta()+((double)_genes[j].getRadial()/((360/_symmetry) + 1))*Math.PI/_symmetry);
													} else {
														v.setTheta(_genes[j].getTheta()-((double)_genes[j].getRadial()/((360/_symmetry) + 1))*Math.PI/_symmetry);
													}										
												} else {
													if (_genes[j].getStack() == 2) {
														if (_genes[j].getChiral() > 0) {
															v.setTheta(_genes[j].getTheta()+((double)_genes[j].getRadial()/225)*Math.PI/_symmetry);
														} else {
															v.setTheta(_genes[j].getTheta()-((double)_genes[j].getRadial()/225)*Math.PI/_symmetry);
														}
													} else {
														if (_genes[j].getStack() == 1) {
															if (_genes[j].getChiral() > 0) {
																v.setTheta(_genes[j].getTheta()+((double)_genes[j].getRadial()/135)*Math.PI/_symmetry);
															} else {
																v.setTheta(_genes[j].getTheta()-((double)_genes[j].getRadial()/135)*Math.PI/_symmetry);
															}
														} else {
															v.setTheta(_genes[j].getTheta());
														}
													}
												}
											}
										}
									}
								}
							}
						}
					} else {
						if (_genes[j].getBranch() == -1) {
							x0[i][j] = x1[i][j-1];
							y0[i][j] = y1[i][j-1];
							if (_mirror == 0 || i%2==0)
								v.addDegree(_genes[j].getTheta());
							else
								v.addDegree(-_genes[j].getTheta());
						} else {
						if (_genes[j].getBranch() == 0) {
							x0[i][j]=y0[i][j]=0;
							if (_mirror == 0 || i%2==0)
								v.setTheta(_genes[j].getTheta()+i*2*Math.PI/_symmetry);
							else {
								v.setTheta(_genes[j].getTheta()+(i-1)*2*Math.PI/_symmetry);
								v.invertX();
							}
						} else {
							x0[i][j] = x1[i][_genes[j].getBranch() - 1];
							y0[i][j] = y1[i][_genes[j].getBranch() - 1];
							if (_mirror == 0 || i%2==0)
								v.addDegree(_genes[j].getTheta());
							else
								v.addDegree(-_genes[j].getTheta());
						    }
						}
					}
					
					x1[i][j] = (int) Math.round(v.getX() + x0[i][j]);
					y1[i][j] = (int) Math.round(v.getY() + y0[i][j]);
					
					maxX = Math.max(maxX, Math.max(x0[i][j], x1[i][j]));
					maxY = Math.max(maxY, Math.max(y0[i][j], y1[i][j]));
					minX = Math.min(minX, Math.min(x0[i][j], x1[i][j]));
					minY = Math.min(minY, Math.min(y0[i][j], y1[i][j]));
				}
			}
		} else {
			for (int i=0; i<_symmetry; i++) {
				for (int j=0; j<_genes.length; j++) {
					v.setModulus(_genes[j].getLength());
					if (j==0) {
						x0[i][j]=y0[i][j]=0;
						if (_mirror == 0 || i%2==0)
							v.setTheta(_genes[j].getTheta()+i*2*Math.PI/_symmetry);
						else {
							v.setTheta(_genes[j].getTheta()+(i-1)*2*Math.PI/_symmetry);
							v.invertX();
						}
					} else {
						if (_genes[j].getBranch() == -1) {
							x0[i][j] = x1[i][j-1];
							y0[i][j] = y1[i][j-1];
							if (_mirror == 0 || i%2==0)
								v.addDegree(_genes[j].getTheta());
							else
								v.addDegree(-_genes[j].getTheta());
						} else {
						if (_genes[j].getBranch() == 0) {
							x0[i][j]=y0[i][j]=0;
							if (_mirror == 0 || i%2==0)
								v.setTheta(_genes[j].getTheta()+i*2*Math.PI/_symmetry);
							else {
								v.setTheta(_genes[j].getTheta()+(i-1)*2*Math.PI/_symmetry);
								v.invertX();
							}
						} else {
							x0[i][j] = x1[i][_genes[j].getBranch() - 1];
							y0[i][j] = y1[i][_genes[j].getBranch() - 1];
							if (_mirror == 0 || i%2==0)
								v.addDegree(_genes[j].getTheta());
							else
								v.addDegree(-_genes[j].getTheta());
						    }
						}
					}
					
					x1[i][j] = (int) Math.round(v.getX() + x0[i][j]);
					y1[i][j] = (int) Math.round(v.getY() + y0[i][j]);
					
					maxX = Math.max(maxX, Math.max(x0[i][j], x1[i][j]));
					maxY = Math.max(maxY, Math.max(y0[i][j], y1[i][j]));
					minX = Math.min(minX, Math.min(x0[i][j], x1[i][j]));
					minY = Math.min(minY, Math.min(y0[i][j], y1[i][j]));
				}
			}
		}
				
		g2.translate(width/2, height/2);
		if (maxX-minX > width)
			scale = (double)width/(double)(maxX-minX);
		if (maxY-minY > height)
			scale = Math.min(scale, (double)height/(double)(maxY-minY));
		g2.scale(scale, scale);
		
		for (int i=0; i<_symmetry; i++) {
			for (int j=0; j<_genes.length; j++) {
				x0[i][j]+=(-minX-maxX)/2;
				x1[i][j]+=(-minX-maxX)/2;
				y0[i][j]+=(-minY-maxY)/2;
				y1[i][j]+=(-minY-maxY)/2;
				g2.setColor(_genes[j].getColor());
				g2.drawLine(x0[i][j],y0[i][j],x1[i][j],y1[i][j]);
			}
		}
	}
}

