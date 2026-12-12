Feature: Revise a fixture
  People allowed to write in a project revise its fixtures. The same rules apply as when
  creating them.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And the project "Rocket" has the domain entity "Customer" with the properties "email: string; age: integer?"
    And the project "Rocket" has the domain entity "Passport" with the properties "number: string"
    And the project "Rocket" has the domain entity "Order" with the associations "passport: eventually one Passport as order: one"
    And the domain entity "Customer" has the fixture "Ada" with the values "email = ada@example.com"
    And the domain entity "Customer" has the fixture "Grace" with the values "email = grace@example.com"
    And the domain entity "Passport" has the fixture "P-1" with the values "number = 001"
    And the domain entity "Order" has the fixture "First order" with the values "" and the links "passport = P-1"
    And the domain entity "Order" has the fixture "Second order"

  Scenario: Revising a fixture
    Given I am signed in as Alice
    When I want to revise a fixture with:
      | fixture         | Ada                                |
      | entity          | Customer                           |
      | name            | Ada Lovelace                       |
      | property values | email = ada@example.org; age = 36 |
    Then the answer contains:
      | name                           | Ada Lovelace             |
      | property values' string value  | ada@example.org, nothing |
      | property values' integer value | nothing, 36              |

  Scenario: A fixture keeps its own links
    Given I am signed in as Alice
    When I want to revise a fixture with:
      | fixture            | First order    |
      | entity             | Order          |
      | name               | First order    |
      | association values | passport = P-1 |
    Then the answer contains:
      | association values' target fixture | P-1 |

  Scenario: A target linked by another fixture cannot be linked again
    Given I am signed in as Alice
    When I want to revise a fixture with:
      | fixture            | Second order   |
      | entity             | Order          |
      | name               | Second order   |
      | association values | passport = P-1 |
    Then it fails because the domain fixture is invalid
    And the violations are:
      | property path     | message                                                                       |
      | associationValues | The "passport" association cannot link more than one source fixture to "P-1". |

  Scenario: Fixture names are unique within an entity
    Given I am signed in as Alice
    When I want to revise a fixture with:
      | fixture         | Ada                     |
      | entity          | Customer                |
      | name            | Grace                   |
      | property values | email = ada@example.com |
    Then it fails because the domain fixture already exists

  Scenario: Revising a fixture that does not exist
    Given I am signed in as Alice
    When I want to delete a fixture with:
      | fixture | Grace |
    And I want to revise a fixture with:
      | fixture         | Grace                     |
      | entity          | Customer                  |
      | name            | Grace                     |
      | property values | email = grace@example.com |
    Then it fails because the domain fixture does not exist

  Scenario: Members who may only read cannot revise fixtures
    Given I am signed in as Bob
    When I want to revise a fixture with:
      | fixture         | Ada                     |
      | entity          | Customer                |
      | name            | Ada                     |
      | property values | email = ada@example.org |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to revise a fixture with:
      | fixture         | Ada                     |
      | entity          | Customer                |
      | name            | Ada                     |
      | property values | email = ada@example.org |
    Then it fails because the project is archived
